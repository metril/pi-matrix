/* style: inside - looking out from a cosy interior.
   Interiors are static layers captured once (palette index + light level) and re-toned each frame. */
/* fast local versions of the pixel helpers: integer coercion, clipped once per run */
var M = Math;
function fl_(v) { var n = v | 0; return v < n ? n - 1 : n; }
function px(x, y, c, a) {
  x = fl_(x); y = fl_(y); if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return;
  if (typeof c === 'string') c = hc[c] || C(c);
  var i = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; }
  else if (a > 0) { fb[i] = (fb[i] + (c[0] - fb[i]) * a + 0.5) | 0; fb[i + 1] = (fb[i + 1] + (c[1] - fb[i + 1]) * a + 0.5) | 0; fb[i + 2] = (fb[i + 2] + (c[2] - fb[i + 2]) * a + 0.5) | 0; }
}
function rect(x, y, w, h, c, a) {
  x = fl_(x); y = fl_(y); w = M.ceil(w); h = M.ceil(h); if (typeof c === 'string') c = hc[c] || C(c);
  var xa = x < clip.x0 ? clip.x0 : x, xb = x + w > clip.x1 ? clip.x1 : x + w, ya = y < clip.y0 ? clip.y0 : y, yb = y + h > clip.y1 ? clip.y1 : y + h, i, j, n, r = c[0], g = c[1], b = c[2], f = a === undefined || a >= 1;
  if (!f && !(a > 0)) return;
  for (j = ya; j < yb; j++) for (n = xa, i = (j * W + xa) * 3; n < xb; n++, i += 3) {
    if (f) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; }
    else { fb[i] = (fb[i] + (r - fb[i]) * a + 0.5) | 0; fb[i + 1] = (fb[i + 1] + (g - fb[i + 1]) * a + 0.5) | 0; fb[i + 2] = (fb[i + 2] + (b - fb[i + 2]) * a + 0.5) | 0; }
  }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, i = r, j; for (j = -r; j <= r; j++) { i = r; while (i > 0 && i * i + j * j > rr) i--; rect(cx - i, cy + j, 2 * i + 1, 1, c, a); } }
function ep(x, y, c, a) { x = fl_(x); y = fl_(y); if (x < 0 || y < 0 || x >= W || y >= H) return; if (ZONE[y * W + x]) a = (a === undefined ? 1 : a) * 0.5; px(x, y, c, a); }
function halo(cx, cy, r, c, a) {
  var i, j, d, q, r2 = r * r; if (typeof c === 'string') c = hc[c] || C(c);
  for (j = -r; j <= r; j++) { if (cy + j < 0 || cy + j >= H) continue; for (i = -r; i <= r; i++) { d = i * i + j * j; if (d > r2 || cx + i < 0 || cx + i >= W) continue; d = a * (1 - M.sqrt(d) / r); q = ((cy + j) * W + cx + i) * 3; fb[q] = M.min(255, fb[q] + c[0] * d); fb[q + 1] = M.min(255, fb[q + 1] + c[1] * d); fb[q + 2] = M.min(255, fb[q + 2] + c[2] * d); } }
}
function sprite(rows, pal, x, y, flip, a) { for (var j = 0; j < rows.length; j++) for (var i = 0, w = rows[j], n = w.length; i < n; i++) { var col = pal[w.charAt(flip ? n - 1 - i : i)]; if (col) px(x + i, y + j, col, a); } }
function line(x0, y0, x1, y1, c, a) { var dx = x1 - x0, dy = y1 - y0, n = M.max(1, M.round(M.max(M.abs(dx), M.abs(dy)))), i; if (typeof c === 'string') c = C(c); for (i = 0; i <= n; i++) px(x0 + dx * i / n + 0.5, y0 + dy * i / n + 0.5, c, a); }
function pine(cx, by, h, col, hi, sway, snow) {
  var top = by - h, tl = h < 12 ? 3 : 5, j, tier, jt, hw, off;
  for (j = 0; j < h; j++) { tier = (j / tl) | 0; jt = j % tl; hw = j === 0 ? 0 : M.round(0.5 + tier * 1.1 + jt * 0.6); off = M.round(sway * (1 - j / h) * (1 - j / h)); hl(cx - hw + off, top + j, hw * 2 + 1, col); if (hi) hl(cx - hw + off, top + j, M.max(1, hw >> 1), hi); if (snow && jt === 0 && j > 0) hl(cx - hw + off, top + j, hw + 1, snow); if (snow && j < 2) hl(cx - hw + off, top + j, hw * 2 + 1, snow); }
}
/* events are painted inside the view (behind frame and glass); evEnd dissolves them out over x 86-95 */
var EVS = new Uint8Array(W * H * 3), EVA = false;
function evIn(c, id) { var e = evOf(c, id); EVA = !!e; if (e) EVS.set(fb); return e; }
function evEnd() {
  if (!EVA) return; EVA = false; var x, y, i, n, f;
  for (x = 86; x < W; x++) { f = M.min(1, (x - 85) / 10); for (y = 0; y < H; y++) for (i = (y * W + x) * 3, n = 0; n < 3; n++, i++) fb[i] = (fb[i] + (EVS[i] - fb[i]) * f + 0.5) | 0; }
}
/* sky ramp from k.sky, recomputed only when it moves */
function skyFill(k, y0, y1, n, tint) {
  var z = k.s, key = k.sky.join() + n, h = y1 - y0, b, L = z.skc;
  if (!L || z.skk !== key) { z.skk = key; L = z.skc = []; for (b = 0; b < n; b++) { var tt = (b + 0.5) / n, col = tt < 0.5 ? mixLab(k.sky[0], k.sky[1], tt * 2) : mixLab(k.sky[1], k.sky[2], (tt - 0.5) * 2); L.push(tint ? tint(col, tt) : col); } }
  for (b = 0; b < n; b++) { var ya = M.round(b * h / n), yb = M.round((b + 1) * h / n); rect(0, y0 + ya, W, yb - ya, k.fl > 0.02 ? mix(L[b], '#c8ccf4', k.fl * 0.3) : L[b]); }
}
var LAY = {}, KR = 255, KG = 0, KB = 254, LV = 16;
/* build a layer by painting with the normal helpers; lm(x,y) gives lamp light 0..1 */
function layer(key, fn, lm) {
  var L = LAY[key]; if (L) return L;
  var save = fb.slice(), i, p, h, map = {}, pal = [], pos = [], idx = [], sc = [clip.x0, clip.y0, clip.x1, clip.y1];
  noClip(); for (i = 0; i < W * H; i++) { fb[i * 3] = KR; fb[i * 3 + 1] = KG; fb[i * 3 + 2] = KB; }
  fn();
  for (i = 0; i < W * H; i++) {
    p = i * 3; if (fb[p] === KR && fb[p + 1] === KG && fb[p + 2] === KB) continue;
    h = fb[p] * 65536 + fb[p + 1] * 256 + fb[p + 2];
    if (map[h] === undefined) { map[h] = pal.length; pal.push([fb[p], fb[p + 1], fb[p + 2]]); }
    pos.push(i); idx.push(map[h] * LV + M.round(clamp(lm ? lm(i % W, (i / W) | 0) : 0.4, 0, 1) * (LV - 1)));
  }
  fb.set(save); clip.x0 = sc[0]; clip.y0 = sc[1]; clip.x1 = sc[2]; clip.y1 = sc[3];
  return LAY[key] = { pal: pal, pos: new Uint16Array(pos), idx: new Uint16Array(idx), lut: new Uint8Array(pal.length * LV * 3) };
}
function hole(x, y) { px(x, y, [KR, KG, KB]); }
function blit(L, tone, gain) {
  gain = gain || 1;
  var i, j, n = L.pal.length, lut = L.lut, q = 0, c, a, b;
  for (i = 0; i < n; i++) for (j = 0; j < LV; j++) { c = tone(L.pal[i], j / (LV - 1) * gain); lut[q++] = c[0]; lut[q++] = c[1]; lut[q++] = c[2]; }
  for (i = 0, n = L.pos.length; i < n; i++) { a = L.pos[i] * 3; b = L.idx[i] * 3; fb[a] = lut[b]; fb[a + 1] = lut[b + 1]; fb[a + 2] = lut[b + 2]; }
}
function fall(cx, cy, r) { return function (x, y) { var dx = x - cx, dy = y - cy; return clamp(1.05 - M.sqrt(dx * dx + dy * dy) / r, 0, 1); }; }
/* begin: context plus smoothed weather, lamp level, sky ramp and toners. Every weather look reads the eased k.ov (overcast) k.ra (rain) k.sno k.stm */
var OVC = [[['#8c9abc', '#a6b2ca', '#c4cddc'], ['#6c6494', '#8e789e', '#c096a0'], ['#2c3664', '#384274', '#4a5484']],
  [['#b0bcd4', '#c2ccde', '#dce3ec'], ['#8a80a8', '#a898b4', '#ccb0bc'], ['#3a4474', '#485284', '#5e6a9a']],
  [['#5c6a8e', '#7280a0', '#8f9cb6'], ['#4c4a78', '#665c88', '#8a7690'], ['#1f2750', '#29325e', '#384272']],
  [['#444e74', '#545f86', '#727e9c'], ['#363462', '#484472', '#68597e'], ['#161c40', '#20284e', '#303a66']]];
function ez(z, n, tg, dt, r) { z[n] = z[n] === undefined ? tg : z[n] + (tg - z[n]) * (1 - M.exp(-dt * r)); return z[n]; }
function begin(c, o) {
  var k = wk(c, o), z = c.st.inz || (c.st.inz = {}), i, j;
  k.ov = ez(z, 'ov', k.cloudy ? 1 : 0, k.dt, 1.1); k.ra = ez(z, 'ra', k.rain ? 1 : 0, k.dt, 1.1); k.sno = ez(z, 'sno', k.snow ? 1 : 0, k.dt, 1.1); k.stm = ez(z, 'stm', k.storm ? 1 : 0, k.dt, 1.1);
  k.wet = ez(z, 'wet', k.rain ? 1 : 0, k.dt, 0.4); k.lit = ez(z, 'lit', o.lights || k.storm ? 1 : 0, k.dt, 2); k.z = z; k.su = 1 - clamp(k.ov * 1.5, 0, 1);
  var day = clamp((k.el + 0.2) / 0.75, 0, 1); k.d = day * (1 - 0.06 * k.ov - 0.14 * k.ra - 0.26 * k.stm);
  /* sky ramp: clear colours dissolve into the overcast of the moment */
  var sk = [], du0 = clamp((k.el + 0.25) / 0.35, 0, 1), dy0 = clamp((k.el - 0.1) / 0.4, 0, 1), amt = [k.ov, k.sno, k.ra, k.stm];
  for (i = 0; i < 3; i++) { sk[i] = C(k.sky[i]); for (j = 0; j < 4; j++) if (amt[j] > 0.004) sk[i] = mix(sk[i], mix(mix(OVC[j][2][i], OVC[j][1][i], du0), OVC[j][0][i], dy0), amt[j]); } k.sky = sk;
  k.duskF *= 1 - 0.65 * k.ov;
  /* outside toner: clean moonlit blues, rose at dusk, cool and flat under cloud */
  var nn = 1 - clamp((k.el + 0.3) / 0.6, 0, 1), bl0 = 1 - 0.5 * nn, wet0 = (0.2 * k.ov + 0.1 * k.ra + 0.1 * k.stm - 0.06 * k.sno) * (1 - nn * 0.5), dk = k.duskF * 0.17, dim = 1 - 0.05 * k.ov - 0.1 * k.ra - 0.14 * k.stm + 0.06 * k.sno;
  var memo = {};
  k.T = function (key) {
    if (typeof key === 'string' && memo[key]) return memo[key];
    var col = C(key); var lum = (col[0] * 0.3 + col[1] * 0.55 + col[2] * 0.15) / 255, r = [0, 0, 0], i, tg, v, nb = [44 + 70 * lum, 58 + 104 * lum, 128 + 120 * lum], du = [255, 138, 120], gy = [124, 138, 168];
    for (i = 0; i < 3; i++) { tg = nb[i] * (0.42 + 0.75 * lum); v = lerp(col[i], col[i] * bl0 * 0.4 + tg * 0.68, nn); v += (du[i] - v) * dk; v += (gy[i] - v) * wet0; r[i] = clamp(M.round(v * dim), 0, 255); }
    if (typeof key === 'string') memo[key] = r; return r;
  };
  /* room: overcast drains the warmth, storm hands the room over to its lamps */
  var CO = [1 - 0.14 * k.ov - 0.07 * k.ra, 1 - 0.09 * k.ov - 0.06 * k.ra, 1 - 0.01 * k.ov - 0.03 * k.ra];
  k.R = function (col, lev) {
    var d = k.d, l = k.lit, g = 0.44 + 0.62 * lev, u = [0, 0, 0], i;
    var W1 = [1.08, 0.88, 0.76], U1 = [0.3, 0.33, 0.6], add = [4, 7, 26], cp = k.stm * day;
    for (i = 0; i < 3; i++) { var nt = lerp(lerp(col[i] * U1[i] + add[i], col[i] * 0.6, day), col[i] * W1[i] * g + 5, l), dy = col[i] * (0.96 * CO[i] + l * lev * W1[i] * (0.14 + 0.3 * cp) - 0.16 * cp); u[i] = clamp(M.round(lerp(nt, dy, d) + k.fl * 10), 0, 255); }
    return u;
  };
  return k;
}
/* sun and moon on their own arcs: D day pos, S dusk pos, N night pos; gone under cloud */
function orb(k, D, S, N, r) {
  var u = clamp((k.el - 0.12) / 0.6, 0, 1), sx = lerp(S[0], D[0], u), sy = lerp(S[1], D[1], u) + M.max(0, 0.12 - k.el) * 70, dim = k.su;
  if (dim < 0.02) return; r = r || 4;
  if (k.sunA > 0.02) { disc(M.round(sx), M.round(sy), r + 4, '#ffe9a0', 0.16 * k.sunA * dim); disc(M.round(sx), M.round(sy), r + 2, '#ffe9a0', 0.25 * k.sunA * dim); disc(M.round(sx), M.round(sy), r, k.el < 0.35 ? '#ffb858' : '#fff0a8', k.sunA * dim); }
  var m = clamp((0.05 - k.el) / 0.4, 0, 1);
  if (m > 0.02) { var mx = M.round(N[0]), my = M.round(N[1] + (1 - m) * 16); disc(mx, my, r + 3, '#aebcff', 0.13 * m * dim); disc(mx, my, r, '#f4eed4', m * dim); disc(mx + 2, my - 1, r - 1, mix(k.sky[0], '#f4eed4', 0.12), m * dim * 0.9); }
}
function wStars(k, y0, y1, n, seed) {
  var a = clamp((0.08 - k.el) * 3, 0, 1) * k.su, i, r; if (a < 0.03) return; r = rng(seed);
  for (i = 0; i < n; i++) { var sx = M.floor(r() * W), sy = y0 + M.floor(r() * (y1 - y0)), ph = r(), br = 0.5 + r() * 0.5; px(sx, sy, br > 0.85 ? '#ffffff' : '#c8d0ff', a * br * (0.65 + 0.35 * M.sin(k.t * 0.8 + ph * 9))); }
}
/* cloud deck: three scalloped banks sliding at different speeds, darker nearer; lightning blooms inside */
var DKP = null;
function deckP() {
  if (DKP) return DKP; DKP = [];
  for (var l = 0; l < 3; l++) { var a = new Float32Array(256), r = rng(90 + l), x = 0, sp = [19, 24, 32][l]; while (x < 256) { var rr = sp * (0.55 + r() * 0.25), h = 4.5 + l * 1.2 + r() * 3.5; for (var i = -M.ceil(rr); i <= rr; i++) { var q = (M.round(x) + i + 512) & 255, v = h * M.sqrt(M.max(0, 1 - i * i / (rr * rr))); if (v > a[q]) a[q] = v; } x += sp * (0.75 + r() * 0.5); } DKP.push(a); }
  return DKP;
}
function wClouds(k, yo, nn, hy) {
  var i, l, x, P;
  if (k.ov < 0.97) { /* fair-weather cloud */
    var cc = mix(mix('#ffffff', '#ffb8a0', k.duskF * 0.6), '#5a68b4', k.nightF * 0.8), cs = mix(mix('#c4d4ee', '#d87aa0', k.duskF * 0.6), '#3c4890', k.nightF), a0 = 1 - k.ov;
    for (i = 0; i < 2; i++) { x = M.round((k.dr * (1.1 - i * 0.35) + i * 88 + 14) % 178 - 28); sprite(CL[i ? 'M' : 'L'], { '#': cc, s: cs }, x, yo + 5 + i * 9, false, a0); }
  }
  if (k.ov < 0.03) return;
  hy = hy || 30; P = deckP(); var lt = mix(mix('#ffffff', '#ffc8b4', k.duskF), '#8c98d4', k.nightF), s = k.s;
  for (l = 0; l < 3; l++) {
    var base = [0.72, 0.44, 0.16][l] * hy * (0.3 + 0.7 * k.ov) + yo, col = mix(mix(k.sky[[1, 1, 0][l]], lt, [0.26, 0.1, 0.05][l] * (1 - 0.3 * k.stm)), k.sky[0], l === 2 ? 0.7 : 0), un = scl(col, 0.86 - 0.05 * k.stm), hi = mix(col, lt, 0.2 - 0.08 * k.stm), of = k.dr * [0.7, 1.15, 1.8][l] * (1 - 0.35 * k.stm);
    for (x = 0; x < W; x++) {
      var h = P[l][(x - M.floor(of) + 65536) & 255], yb = M.round(base + h), a = k.ov, c1 = col, c2 = un, c3 = hi;
      if (k.fl > 0.02 && l < 2) { var f = k.fl * 0.75 * M.max(0, 1 - M.abs(x - s.lx) / 34); if (f > 0) { c1 = mix(col, '#dcdcff', f); c2 = mix(un, '#c4c4ff', f * 0.7); c3 = c1; } }
      vl(x, 0, yb - 2, c1, a); vl(x, yb - 2, 2, c2, a); if (h > 5) vl(x, M.round(base) - 3, 2, c3, a);
    }
  }
}
function grid(n, fn) { var a = []; for (var i = 0; i < n; i++) a.push(fn(i)); return a; }
/* rain on glass: fat drops that sit, swell, merge and run with a clear track; in storms the pane streams. slant = dx per dy */
function glass(c, k, x0, y0, x1, y1, n, slant) {
  var g = c.st.gl || (c.st.gl = { b: [], tr: [], u: 0 }), b = g.b, i, j, q, w, y, dt = k.dt, hiC = mix('#ffffff', '#c4d2ff', k.nightF * 0.6), loC = mix('#3f5a8c', '#141c50', k.nightF), want = M.round(n * 0.42 * k.wet), sp = 1 + 0.7 * k.stm;
  function nr() { var u = rU(); return u < 0.5 ? 1 : u < 0.85 ? 2 : 3; }
  slant = slant || 0; g.u += dt * (1 + k.stm);
  if (k.stm > 0.05) { var nc = M.round((x1 - x0) / 24); for (i = 0; i < nc; i++) for (y = y0; y <= y1; y++) { var xs = x0 + (i + 0.5) * 24 + M.sin(i * 5) * 5 + M.sin(y * 0.12 - g.u * 0.6 + i * 2) * 0.9 + (y - y0) * slant, sa = k.stm * (0.2 + 0.2 * M.sin(y * 0.26 - g.u * 3 + i * 1.7)); if (sa > 0.02) { ep(xs, y, hiC, sa * 1.3); ep(xs + 1, y, loC, sa * 0.7); } } }
  while (b.length < want) b.push({ x: rR(x0, x1), y: rR(y0, y1), r: nr(), h: rR(0.3, 16), v: 0, a: 0 });
  if (b.length > want) b.pop();
  for (i = g.tr.length - 1; i >= 0; i--) { q = g.tr[i]; q.a -= dt * 0.4; if (q.a <= 0) g.tr.splice(i, 1); else { ep(q.x, q.y, hiC, q.a * (q.r > 2 ? 0.45 : 0.22)); if (q.r > 2) ep(q.x + 1, q.y, loC, q.a * 0.3); } }
  for (i = b.length - 1; i >= 0; i--) {
    q = b[i]; q.a = M.min(1, q.a + dt * 2); q.h -= dt * sp;
    if (q.v > 0) {
      var oy = M.floor(q.y); q.y += q.v * dt; q.x += q.v * dt * slant;
      if (M.floor(q.y) !== oy && g.tr.length < 420) g.tr.push({ x: q.x, y: oy - 2, a: 1, r: q.r });
      for (j = b.length - 1; j >= 0; j--) { w = b[j]; if (w !== q && !w.v && M.abs(w.x - q.x) < 3 && M.abs(w.y - q.y) < 3) { q.r = 3; q.h += 0.6; q.v = M.min(34, q.v + 4); w.x = rR(x0, x1); w.y = rR(y0, y1); w.a = 0; w.r = 1; w.h = rR(2, 10); } }
      if (q.h <= 0) { q.v = 0; q.h = rR(1, 6); }
      if (q.y > y1) { q.x = rR(x0, x1); q.y = rR(y0, y0 + (y1 - y0) * 0.5); q.v = 0; q.a = 0; q.r = nr(); q.h = rR(1, 9); }
    } else if (q.h <= 0) { q.r = M.max(2, q.r); q.v = rR(10, 20) * sp; q.h = rR(0.8, 3); }
    if (q.r > 2) { ep(q.x, q.y - 1, hiC, 0.95 * q.a); ep(q.x + 1, q.y - 1, hiC, 0.5 * q.a); ep(q.x, q.y, hiC, 0.8 * q.a); ep(q.x + 1, q.y, loC, 0.3 * q.a); ep(q.x + 2, q.y, loC, 0.5 * q.a); ep(q.x, q.y + 1, loC, 0.5 * q.a); ep(q.x + 1, q.y + 1, hiC, 0.75 * q.a); ep(q.x + 2, q.y + 1, hiC, 0.5 * q.a); ep(q.x + 1, q.y + 2, loC, 0.55 * q.a); }
    else if (q.r > 1) { ep(q.x, q.y, hiC, 0.95 * q.a); ep(q.x + 1, q.y, hiC, 0.5 * q.a); ep(q.x, q.y + 1, loC, 0.5 * q.a); ep(q.x + 1, q.y + 1, hiC, 0.65 * q.a); }
    else ep(q.x, q.y, hiC, 0.4 * q.a);
  }
}
/* precipitation beyond the glass: coherent slanted streaks, or slow flakes in two depths */
function beyond(c, k, x0, y0, x1, y1, n) {
  var g = c.st.by || (c.st.by = { a: [] }), i, j, q, on = k.snow || k.rain, amt = M.max(k.ra, k.sno); if (on) g.sn = k.snow;
  if (amt < 0.03) return; var sl = 0.08 + k.wf * 0.62, m = g.sn ? M.round(n * 1.35) : M.round(n * (0.95 + 0.4 * k.stm)), len = k.stm > 0.5 ? 6 : 4, cr = mix('#f2f8ff', '#b4c8ff', k.nightF * 0.8);
  while (g.a.length < 180) g.a.push({ x: rR(x0, x1), y: rR(y0, y1), z: rU(), ph: rR(0, 6) });
  for (i = 0; i < m && i < 180; i++) {
    q = g.a[i];
    if (g.sn) { q.y += (4 + q.z * 6) * k.dt; q.x += (0.6 + k.wf * 14) * (0.5 + q.z * 0.5) * k.dt; }
    else { var v = (70 + q.z * 28) * (1 + 0.25 * k.stm) * k.dt; q.y += v; q.x += v * sl; }
    if (q.y > y1 + 4) { q.y = y0 - rR(0, 6); q.x = rR(x0 - (y1 - y0) * sl, x1); } if (q.x > x1) q.x -= x1 - x0;
    if (g.sn) { var fx = q.x + M.sin(k.t * 0.8 + q.ph) * 1.4; ep(fx, q.y, '#ffffff', amt * (0.6 + q.z * 0.4)); if (q.z > 0.6) { ep(fx + 1, q.y, '#ffffff', amt * 0.9); ep(fx, q.y + 1, '#ffffff', amt * 0.7); ep(fx + 1, q.y + 1, '#ffffff', amt * 0.5); } }
    else { var al = amt * (q.z > 0.84 ? 0.8 : 0.32 + 0.13 * (1 - k.stm) + q.z * 0.16); for (j = 0; j < len; j++) px(q.x - j * sl, q.y - j, cr, al * (1 - j / (len + 2)) * (inZone(q.x, q.y) ? 0.6 : 1)); }
  }
}
/* wet ground: everything above y0 mirrored below it, trembling */
function wetMir(k, y0, h, a, x0, x1) {
  a *= k.wet; if (a < 0.02) return; var x, y, i, j, n, s; x0 = x0 || 0; x1 = x1 || W;
  for (y = 0; y < h; y++) { s = y0 - 1 - M.round(y * 1.7); if (s < 0) break; var o = M.round(M.sin(y * 1.1 + k.t * 2.2) * 0.8), f = a * (1 - 0.4 * y / h); for (x = x0; x < x1; x++) { i = ((y0 + y) * W + x) * 3; j = (s * W + clamp(x + o, x0, x1 - 1)) * 3; for (n = 0; n < 3; n++) fb[i + n] = (fb[i + n] + (fb[j + n] - fb[i + n]) * f + 0.5) | 0; } }
}
/* splash rings on ground or water */
function rings(k, x0, x1, y0, y1, n, a) {
  if (k.ra < 0.05) return; a = (a || 0.8) * k.ra; n = M.round(n * (1 + 0.5 * k.stm));
  for (var i = 0; i < n; i++) { var u = k.t * 1.25 + hsh(i * 7.1), cy = M.floor(u), f = u - cy, X = M.round(x0 + hsh(i * 3.3 + cy * 1.7) * (x1 - x0)), Y = M.round(y0 + hsh(i * 5.9 + cy * 2.3) * (y1 - y0)), r = M.round(f * 4), al = a * (1 - f); if (f < 0.25) { vl(X, Y - 2, 2, '#ffffff', al); px(X - 1, Y - 1, '#ffffff', al * 0.6); px(X + 1, Y - 1, '#ffffff', al * 0.6); } else { px(X - r, Y, '#f0f8ff', al); px(X + r, Y, '#f0f8ff', al); hl(X - r + 1, Y + 1, r * 2 - 1, '#f0f8ff', al * 0.7); hl(X - r + 1, Y - 1, r * 2 - 1, '#f0f8ff', al * 0.4); } }
}
function hazeOver(k, y0, y1, amt) {
  var a = k.haze * (amt || 0.5) + 0.05 * k.ov + 0.08 * k.ra + 0.06 * k.sno; if (a < 0.03) return;
  var col = mix(mix(mix('#d6e0ee', k.sky[2], k.ov), '#f0b8a0', k.duskF * 0.7), '#4a559c', k.nightF), y; for (y = y0; y < y1; y++) hl(0, y, W, col, a * M.sin((y - y0 + 0.5) / (y1 - y0) * PI));
}
/* one walker, hgt px tall; um 0-1 opens an umbrella */
/* small bird: resting or flapping; d = facing */
function bird(X, Y, d, col, bel, fly, t, a) {
  if (a < 0.02) return; X = M.round(X); Y = M.round(Y); disc(X, Y, 3, col, a); rect(X - 2 + (d > 0 ? 1 : 0), Y + 1, 4, 2, bel, a); disc(X + 3 * d, Y - 3, 2, col, a); hl(d > 0 ? X + 5 : X - 6, Y - 3, 2, '#ffd060', a); px(X + 4 * d, Y - 4, '#2a2850', a); line(X - 3 * d, Y, X - 7 * d, Y - 2, scl(col, 0.8), a); line(X - 3 * d, Y + 1, X - 7 * d, Y - 1, scl(col, 0.8), a);
  if (fly) rect(X - 1, M.sin(t * 13) > 0 ? Y - 6 : Y, 3, 5, scl(col, 0.8), a); else vl(X, Y + 3, 2, '#ffd060', a);
}
function person(X, base, hgt, col, hat, step, a, um, dir) {
  if (a < 0.02) return; X = M.round(X); var top = base - hgt + (M.sin(step * 2) > 0 ? 1 : 0), lg = M.round(M.sin(step) * 2.4), cd = scl(col, 0.8), hip = M.round(hgt * 0.7);
  rect(X - 1 + lg, base - 7, 2, 7, cd, a); rect(X - lg, base - 7, 2, 7, scl(col, 0.65), a); rect(X - 2, top + 5, 5, 1, col, a); rect(X - 3, top + 6, 7, hip - 5, col, a); vl(X + (dir < 0 ? -1 : 1), top + 8, 6, cd, a);
  rect(X - 1, top + 1, 3, 4, '#ffd0b0', a * 0.85); rect(X - 2, top, 5, 2, hat, a);
  if (um > 0.03) { for (var j = 0; j < 4; j++) hl(X - 3 - j - (j > 1 ? 1 : 0), top - 6 + j, 7 + j * 2 + (j > 1 ? 2 : 0), j ? hat : mix(hat, '#ffffff', 0.35), um * a); vl(X, top - 2, 2, cd, um * a); }
}
/* leaf along a bending spine */
function leaf(x, y, ang, len, wid, bend, col, rib) {
  var i, j, n = M.ceil(len * 1.3), hw, a, dx, dy; col = C(col); rib = rib && C(rib);
  for (i = 0; i <= n; i++) {
    var u = i / n; a = ang + bend * u; dx = M.cos(a); dy = M.sin(a); x += dx * len / n; y += dy * len / n;
    hw = wid * M.sin(PI * M.pow(u, 0.75));
    for (j = -hw; j <= hw; j += 0.6) px(x - dy * j, y + dx * j, col);
    if (rib && u < 0.92) px(x, y, rib);
  }
}
function poly(pts, col, a) {
  var y, i, j, xs, n = pts.length, f = typeof col === 'function';
  for (y = 0; y < H; y++) {
    xs = []; for (i = 0, j = n - 1; i < n; j = i++) { var p = pts[i], q = pts[j]; if ((p[1] <= y + 0.5) !== (q[1] <= y + 0.5)) xs.push(p[0] + (y + 0.5 - p[1]) / (q[1] - p[1]) * (q[0] - p[0])); }
    xs.sort(function (m, w) { return m - w; });
    for (i = 0; i + 1 < xs.length; i += 2) for (j = M.round(xs[i]); j < M.round(xs[i + 1]); j++) { if (f) col(j, y); else px(j, y, col, a); }
  }
}
function tline(x0, y0, x1, y1, th, col) { var n = M.ceil(M.max(M.abs(x1 - x0), M.abs(y1 - y0))) * 2, i, h = th / 2; for (i = 0; i <= n; i++) rect(M.round(lerp(x0, x1, i / n) - h + 0.01), M.round(lerp(y0, y1, i / n) - h + 0.01), th, th, col); }
function glow(k, x, y, r, a, col) { if (k.lit > 0.02) halo(M.round(x), M.round(y), r, col || '#ff9a3c', a * k.lit * (1 - k.d * 0.6)); }
function crown(x, y, r, col, hi) { disc(x, y, r, col); disc(x - r + 1, y + 2, r - 2, col); disc(x + r - 1, y + 2, r - 2, col); disc(x - 1, y - 2, M.max(1, r - 3), hi); }
/* steam: ribbons that rise, widen, curl over and thin out */
function steam(k, x, y, h, a, lean) {
  lean = lean || 0;
  for (var s = 0; s < 3; s++) for (var j = 0; j < h; j++) { var u = j / h, am = a * M.pow(1 - u, 0.8) * M.min(1, j / 4 + 0.2) * (0.72 + 0.28 * M.sin(j * 0.3 - k.t * 1.9 + s * 2)), off = M.sin(j * 0.3 - k.t * 1.9 + s * 2.1) * (0.5 + u * 3.4) + M.sin(k.t * 0.5 + s) * u * 3 + j * lean, wd = u < 0.3 ? 2 : 3; rect(M.round(x + s * 3 + off), y - j, wd, 1, '#ffffff', am); }
}

/* 1 cafe pane ------------------------------------------------------------- */
/* One counter, one street, one bell tower and one red tram, in twelve different days:
   clear = lunch on the terrace; cloudy = market day; rain = steamed glass over a street of umbrellas and reflections;
   snow = building a snowman across from the cocoa; storm = the power is out and a candle holds the room;
   windy (clear or cloudy, 20 mph and up) = hats, leaves and newspapers loose in the street, cake inside;
   partly = a painter chasing the light; fog = lamps and a stranger; downpour = paper boats in a running street;
   hail = marbles of ice off every table; sleet = slush, a slip and a rescue; lightning = the whole street out to watch. */
W3.strip = W3.strip || false;
var CUP = ['..wwwwwwwwwwwwww....', '.wcccccccccccccvw...', '.wwwwwwwwwwwwwwvwvv.', '.wwrrrrrrrrrrrrvv.vv', '.wwwwwwwwwwwwwwvv..v', '.wwwwwwwwwwwwwwvv.vv', '..wwwwwwwwwwwwvvvvv.', '..wwwwwwwwwwwwvv....', '...wwwwwwwwwwvv.....', '....wwwwwwwvvv......', 'ssssssssssssssssss..', '.sssssssssssssssss..'];
var CAFOG = null;
/* where breath mists the pane: thick at the edges, one broad sleeve-wipe in the middle right */
function cafog() {
  if (CAFOG) return CAFOG; CAFOG = new Float32Array(W * H);
  for (var y = 0; y < 52; y++) for (var x = 4; x < 124; x++) {
    var cx = clamp(x, 60, 101), cy = 33 - (cx - 79) * 0.1 + M.sin(cx * 0.13) * 1.2, d = M.sqrt((x - cx) * (x - cx) * 0.8 + (y - cy) * (y - cy)), e = 15.5 + M.sin(x * 0.31 + y * 0.2) * 0.8;
    CAFOG[y * W + x] = (0.6 + 0.16 * clamp((y - 20) / 30, 0, 1)) * (0.06 + 0.94 * smooth01(d, e - 2.5, e + 1.5));
  }
  return CAFOG;
}
/* the heart, as a finger draws it: ordered points, round the left lobe then the right */
var HEART = (function () { var a = [], i, u; for (i = 0; i <= 44; i++) { u = -i / 44 * TAU; a.push([33 + 7.4 * M.pow(M.sin(u), 3) * (u < 0 ? 1 : 1), 28 - (6.4 * M.cos(u) - 2.5 * M.cos(2 * u) - M.cos(3 * u) - 0.5 * M.cos(4 * u)) * 1.02]); } return a; })();
/* frost ferns: curved stems with paired barbs climbing from the lower corners */
var FERN = null;
function ferns() {
  if (FERN) return FERN; FERN = [];
  [[4, 51, -1.15, 27, 0.012], [8, 52, -0.55, 21, -0.02], [4, 40, -1.45, 17, 0.03], [123, 51, -2.0, 26, -0.012], [118, 52, -2.65, 19, 0.02], [123, 38, -1.7, 15, -0.03]].forEach(function (f, n) {
    var x = f[0], y = f[1], a = f[2], i, s, j; for (i = 0; i < f[3]; i++) { x += M.cos(a); y += M.sin(a); a += f[4] * 1.6; var u = i / f[3]; FERN.push([x, y, u * 0.8, 1]); if (i % 3 === 1) for (s = -1; s <= 1; s += 2) { var L = (1 - u) * 6.5 * M.min(1, 0.4 + u * 3), b = a + s * 0.95; for (j = 1; j < L; j++) FERN.push([x + M.cos(b) * j, y + M.sin(b) * j, u * 0.8 + j / 30, 0.75]); } }
  });
  return FERN;
}
/* wide shallow umbrella; tip at y */
function brolly(X, y, hw, col, a) {
  X = M.round(X); y = M.round(y); var j, n = 6, hi = mix(col, '#ffffff', 0.35), lo = scl(col, 0.72); vl(X, y - 1, 1, lo, a);
  for (j = 0; j < n; j++) { var w = M.round(hw * M.pow((j + 0.6) / n, 0.72)); hl(X - w, y + j, w * 2 + 1, col, a); hl(X - w + 1, y + j, M.max(1, M.round(w * 0.45)), hi, a); hl(X + M.round(w * 0.45), y + j, w - M.round(w * 0.45) + 1, lo, a); }
  vl(X - hw, y + n, 1, lo, a); vl(X, y + n, 1, lo, a); vl(X + hw, y + n, 1, lo, a);
}
/* a posed figure. p: h height, d facing, ln lean of the head, co coat, lg legs, st stride phase, sd stride, lc coat length, w half width, ht hat kind, hc hat colour, hr hair, ar hands relative to the shoulder */
/* a soft glow that tints instead of adding, for light in pale fog */
function soft(cx, cy, r, c, a) { c = C(c); for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var d = M.sqrt(i * i + j * j) / r; if (d < 1) px(cx + i, cy + j, c, a * M.pow(1 - d, 1.4)); } }
/* upright bicycle ridden by distance: spokes and pedals turn with X. c: frame, coat, dark leg, light leg, skin, hat */
function cyclist(X, B, d, c, a) {
  var x = M.round(X), w = X / 4, p = X / 5.5, i, n, bx = x - d, by = B - 5, hx = x - 4 * d, hy = B - 13;
  for (i = -1; i < 2; i += 2) { ring(x + i * 6, B - 4, 4, c[0], a); for (n = 0; n < 2; n++) line(x + i * 6 - M.cos(w + n * 1.57) * 2.6, B - 4 - M.sin(w + n * 1.57) * 2.6, x + i * 6 + M.cos(w + n * 1.57) * 2.6, B - 4 + M.sin(w + n * 1.57) * 2.6, mix(c[0], '#ffffff', 0.35), a * 0.8); }
  function leg(q, col) { var fx = bx + M.cos(q) * 2.4, fy = by + M.sin(q) * 2.4, kx = (hx + fx) / 2 + d * 3, ky = (hy + fy) / 2 - 1; limb(hx, hy, kx, ky, col, a); limb(kx, ky, fx, fy, col, a); hl(fx - (d < 0 ? 1 : 0), fy + 1, 3, c[0], a); }
  leg(p * d + PI, c[2]); line(x - 6 * d, B - 4, bx, by, c[0], a); line(x - 6 * d, B - 4, x - 3 * d, B - 11, c[0], a); line(bx, by, x + 4 * d, B - 10, c[0], a); line(x - 3 * d, B - 11, x + 4 * d, B - 10, c[0], a); line(x + 6 * d, B - 4, x + 4 * d, B - 14, c[0], a); hl(x + 3 * d - 1, B - 14, 3, c[0], a); hl(hx - 1, hy + 1, 4, c[0], a); leg(p * d, c[3]);
  poly([[hx - 2, hy + 1], [x - 3, B - 22], [x + 3, B - 22], [hx + 4, hy + 1]], c[1], a); limb(x, B - 20, x + 3 * d, B - 15, scl(c[1], 1.15), a); rect(x - 2 + d, B - 28, 5, 6, c[4], a); px(x + 2 * d + d, B - 26, '#30284c', a);
}
function limb(x0, y0, x1, y1, c, a) { line(x0, y0, x1, y1, c, a); line(x0 + 1, y0, x1 + 1, y1, c, a); }
/* paint fn moved by dx,dy (mirrored about mx when given): the picture is slid under the brush, painted, and slid back, so nothing is ever faded or redrawn */
var XFR = new Uint8Array(W * H * 3), XFB = [0, 0, 0].map(function () { return new Uint8Array(W * H * 3); }), XFN = 0;
function xf(dx, dy, mx, fn) {
  dx = M.round(dx); dy = M.round(dy); if (!dx && !dy && mx === null) return fn(); if (XFN > 2) return;
  var b = XFB[XFN++], x, y, i, j, xa = M.max(0, -dx), xb = M.min(W, W - dx), sy, c0 = clip.y1; if (xb <= xa) { XFN--; return; }
  /* fb itself is never swapped for another array: that makes every later pixel write slower */
  function go(sv, b, to) { for (y = 0; y < H; y++) { sy = y + dy; if (sy < 0 || sy >= H) continue; if (mx === null) { if (to) b.set(sv.subarray((sy * W + xa + dx) * 3, (sy * W + xb + dx) * 3), (y * W + xa) * 3); else sv.set(b.subarray((y * W + xa) * 3, (y * W + xb) * 3), (sy * W + xa + dx) * 3); } else for (x = 0; x < W; x++) { j = 2 * mx - x + dx; if (j < 0 || j >= W) continue; i = (y * W + x) * 3; j = (sy * W + j) * 3; if (to) { b[i] = sv[j]; b[i + 1] = sv[j + 1]; b[i + 2] = sv[j + 2]; } else { sv[j] = b[i]; sv[j + 1] = b[i + 1]; sv[j + 2] = b[i + 2]; } } } }
  b.set(fb); go(b, fb, true); clip.y1 = M.min(H, c0 - dy); fn(); clip.y1 = c0; XFR.set(fb); fb.set(b); go(fb, XFR, false); XFN--;
}
function fig(X, B, p, a) {
  if (a < 0.02) return; X = M.round(X); B = M.round(B); var d = p.d === 0 ? 0 : p.d || 1, w = p.w || 3, L = p.ln || 0, hy = B - (p.lh || 8), sy = B - p.h + 7, sk = p.sk, dk = scl(p.co, 0.78), s = M.sin(p.st || 0) * (p.sd === undefined ? 3 : p.sd), hx = X + L, i;
  if (p.lh !== 0) { limb(X - 1, hy, X - 1 - s + (p.ft || 0), B - M.max(0, -s * d) * 0.4, scl(p.lg, 0.8), a); limb(X, hy, X + s + (p.ft || 0), B - M.max(0, s * d) * 0.4, p.lg, a); }
  if (p.ar && p.ar[1]) limb(hx - 1, sy + 1, hx + p.ar[1][0], sy + p.ar[1][1], dk, a);
  poly([[X - w, hy + (p.lc || 2)], [hx - w + 1, sy], [hx + w, sy], [X + w + 1, hy + (p.lc || 2)]], p.co, a); vl(X - d * (w - 1), sy + 3, hy - sy, dk, a);
  rect(hx - 2, sy - 6, 5, 6, sk, a); px(hx - 2 * d + (d < 0 ? 0 : 0), sy - 1, scl(sk, 0.85), a); if (!p.bk) { px(hx + d, sy - 4, '#30284c', a); if (d) px(hx + 3 * d, sy - 3, sk, a); else px(hx + 2, sy - 4, '#30284c', a); } d = d || 1;
  if (p.hr) { rect(hx - 2, sy - 7, 5, 2, p.hr, a); vl(hx - 2 * d, sy - 6, p.lo || 3, p.hr, a); if (p.bk) rect(hx - 2, sy - 6, 5, 4, p.hr, a); }
  var H = p.ht, c = p.hc; if (H === 'brim') { hl(hx - 4, sy - 6, 9, c, a); rect(hx - 2, sy - 9, 5, 3, c, a); hl(hx - 2, sy - 7, 5, scl(c, 0.6), a); } else if (H === 'beret') { rect(hx - 3, sy - 8, 6, 2, c, a); hl(hx - 2, sy - 9, 4, c, a); px(hx, sy - 10, c, a); } else if (H === 'sou') { hl(hx - 3 - (d > 0 ? 1 : 0), sy - 6, 8, c, a); rect(hx - 2, sy - 9, 5, 3, c, a); vl(hx - 3 * d, sy - 6, 3, c, a); } else if (H === 'wool') { rect(hx - 2, sy - 8, 5, 3, c, a); rect(hx - 1, sy - 10, 2, 2, '#fff4e8', a); } else if (H === 'bun') { rect(hx - 2, sy - 7, 5, 2, c, a); rect(hx - 2 * d - 1, sy - 9, 3, 3, c, a); vl(hx - 2 * d, sy - 6, 3, c, a); } else if (H === 'hood') { rect(hx - 3, sy - 8, 6, 2, c, a); vl(hx - 3 * d, sy - 7, 7, c, a); vl(hx - 2 * d, sy - 7, 7, c, a); } else if (H === 'cap') { rect(hx - 2, sy - 8, 5, 2, c, a); hl(d > 0 ? hx + 2 : hx - 4, sy - 6, 3, c, a); }
  if (p.ar && p.ar[0]) { var ax = hx + p.ar[0][0], ay = sy + p.ar[0][1]; limb(hx, sy + 1, ax, ay, p.sl || scl(p.co, 1.12), a); rect(ax, ay, 2, 2, sk, a); }
}
W3.add({ id: 'cafepane', name: 'Café Pane', how: 'Twelve days at one café window, each with its own evening and night: a sunny terrace, a painter chasing cloud shadows, a grey market day, a gusty hat chase, a stranger in the fog, paper boats in a downpour, bouncing hail, a slip in the slush, dry lightning, a steamed-up rainy evening of umbrellas and reflections, a snowman across the street, and a power cut by candlelight',
  ev: [{ id: 'dogwalker', mean: 700, dur: 18, night: true, ok: function (q) { return !q.storm; } }, { id: 'balloons', mean: 900, dur: 19, ok: function (q) { return q.clear && !q.night; } }],
  draw: function (c, o) {
    var st = c.st.cafe || (c.st.cafe = { c: 0, tr: 7, stx: 50, h: 9, d: [] }), dt0 = M.min(0.1, c.dt || 0), zz = c.st.inz || (c.st.inz = {}), AC = st.ac || (st.ac = {});
    /* everything in the air changes on an S-curve about ten seconds long; the shared easing is wound back so that it lands on ours */
    function sl2(n, v, rt) { var q = st.q2 || (st.q2 = {}), f = 1 - M.exp(-dt0 * rt); if (!q[n]) q[n] = [v, v]; q[n][0] += (v - q[n][0]) * f; q[n][1] += (q[n][0] - q[n][1]) * f; return q[n][1]; }
    (function () { var rn = o.wx === 'rain' || o.wx === 'storm', V = { ov: [o.wx !== 'clear', 1.1], ra: [rn, 1.1], sno: [o.wx === 'snow', 1.1], stm: [o.wx === 'storm', 1.1], wet: [rn, 0.4], lit: [o.lights || o.wx === 'storm', 2] }, n, f, w = c.st.wk; for (n in V) { f = 1 - M.exp(-dt0 * V[n][1]); var tv = V[n][0] ? 1 : 0; zz[n] = (sl2(n, tv, 0.45) - tv * f) / (1 - f); }
      var TE = (TOD[o.tod] || TOD.day).el, el9 = sl2('el', TE, 0.6), wd9 = sl2('wd', o.wind, 0.45); if (w && w.el !== null) { f = 1 - M.exp(-dt0 * 1.3); w.el = (el9 - TE * f) / (1 - f); f = 1 - M.exp(-dt0 * 0.8); w.wind = (wd9 - o.wind * f) / (1 - f); } })();
    var fl, fh, CX, k = begin(c, o), t = k.t, z = k.z, i, j, x, y, e, a, L = k.lit;
    /* wd, wk, wn: how much of the day, the evening and the night picture is up; each has its own light, not a tint of another */
    var wk1 = k.el > 0.12 ? clamp((0.72 - k.el) / 0.6, 0, 1) : clamp((k.el + 0.45) / 0.57, 0, 1), wn1 = clamp((0.12 - k.el) / 0.57, 0, 1), wd1; if (wk1 < 0.004) wk1 = 0; if (wn1 > 0.996) wn1 = 1; wd1 = 1 - wk1 - wn1; if (wd1 < 0.004) wd1 = 0; if (wd1 > 0.996) wd1 = 1; k.duskF = k.el > 0.12 ? 1 - wd1 : 1; k.nightF = wn1;
    var LI = [], tn = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0;
    /* light that multiplies: near a lamp every material comes back in its own colour, away from it nothing does */
    function pool(cx, cy, rx, ry, g, cr, cg, cb, y0, y1) { if (g < 0.06) return; var xa = M.max(4, M.ceil(cx - rx)), xb = M.min(123, M.floor(cx + rx)), ya = M.max(y0, M.ceil(cy - ry)), yb = M.min(y1, M.floor(cy + ry)), yy, xx, q, v, dy, d; for (yy = ya; yy <= yb; yy++) { dy = (yy - cy) / ry; dy *= dy; q = (yy * W + xa) * 3; for (xx = xa; xx <= xb; xx++, q += 3) { d = (xx - cx) / rx; d = 1 - d * d - dy; if (d <= 0) continue; v = g * d * d; var c0 = fb[q], c1 = fb[q + 1], c2 = fb[q + 2], hd = 1 - M.max(c0, c1, c2) / 262; hd = v * (hd > 0 ? hd : 0) * 1.25; fb[q] = M.min(255, c0 + (c0 + 5) * hd * cr) | 0; fb[q + 1] = M.min(255, c1 + (c1 + 3) * hd * cg) | 0; fb[q + 2] = M.min(255, c2 + c2 * hd * cb) | 0; } } }
    function spill(cx, w2, g) { for (var yy = 39; yy < 52; yy++) { var gw = w2 + (yy - 39) * 0.55, gq = g * (1 - (yy - 39) / 15), a1 = M.max(5, M.round(cx - gw)), b1 = M.min(123, cx + gw), q = (yy * W + a1) * 3, r1 = 1 + gq * 1.25, r2 = 1 + gq * 0.8, r3 = 1 + gq * 0.2; for (var xx = a1; xx < b1; xx++, q += 3) { fb[q] = M.min(255, (fb[q] + 8) * r1) | 0; fb[q + 1] = M.min(255, (fb[q + 1] + 4) * r2) | 0; fb[q + 2] = M.min(255, fb[q + 2] * r3) | 0; } } }
    function lv(n, v, rt) { if (z[n] === undefined) z[n] = v; z[n] += clamp(v - z[n], -k.dt * rt, k.dt * rt); return z[n]; }
    st.c += k.dt;
    /* light and weather ease across; people and props take turns: the old page empties first, then the new one fills */
    var wnd = k.wind, dry = !k.rain && !k.snow && !k.storm; st.gy = dry && (st.gy ? o.wind >= 16 : o.wind >= 20);
    var page = { clear: 'C', partly: 'P', windy: 'W', cloudy: 'O', fog: 'F', rain: 'R', downpour: 'D', hail: 'H', sleet: 'E', snow: 'N', lightning: 'G', storm: 'S' }[o.page] || (k.storm ? 'S' : k.snow ? 'N' : k.rain ? 'R' : st.gy ? 'W' : k.cloudy ? 'O' : 'C'); if (!st.pg) { st.pg = page; st.age = 60; }
    if (st.pg !== page) { /* sun straight after rain earns a rainbow */ if (/[RDHES]/.test(st.pg) && /[CPW]/.test(page) && k.el > 0) st.rb = 0; st.pg = page; st.age = 0; } var pgt = page + tn; if (st.pgt === undefined) st.pgt = pgt; if (st.pgt !== pgt) { st.pgt = pgt; st.age = 0; } st.age += k.dt; function ON(q) { return q.indexOf(pgt) >= 0; }
    /* the cast. Nobody fades: act = has a place, walks to it from the edge and back; pass = always goes the same way through; run = crosses again and again; haul = somebody brings the thing and takes it away */
    var snw = page !== 'N' && z.gM > 0 || page !== 'E' && AC.slump && !AC.slump.out; /* old snow stands in the way: whoever would come in from the left waits until it is gone */
    function turn(s, w) { s.f += clamp(w - s.f, -k.dt * 6, k.dt * 6); s.d = s.f > 0.45 ? 1 : s.f < -0.45 ? -1 : 0; }
    function act(id, on, o) {
      var s = AC[id]; if (!s) s = AC[id] = { x: on ? 0 : o.out, h: on ? 0 : 1, f: o.d || 0, on: on, w: 99, v: 0 }; if (s.on !== on) { s.on = on; s.w = 0; } s.w += k.dt; if (snw && on && s.x === o.out && o.out < 0 && !o.sf) s.w = M.min(s.w, (o.di || 0) * 0.55);
      var tg = on ? 0 : o.out, mv = s.x !== tg && !(on ? s.x === o.out && s.w < (o.di || 0) : s.x === 0 && s.w < (o.de || 0)), dir = tg > s.x ? 1 : -1; if (s.x === o.out) s.f = o.out > 0 ? -1 : 1; turn(s, mv ? dir : s.x === 0 ? o.d || 0 : s.f);
      if (mv) { if (s.x === 0 && s.h < 1) s.h = M.min(1, s.h + k.dt * 3.5); else if (M.abs(s.f - dir) < 0.5) { s.v = M.min(o.v || 25, s.v + k.dt * 60); s.x = M.abs(tg - s.x) <= s.v * k.dt ? tg : s.x + dir * s.v * k.dt; } else s.v = 0; } else { s.v = 0; if (s.x === 0) s.h = M.max(0, s.h - k.dt * 3.5); }
      s.out = s.x === o.out; s.mv = s.h > 0; return s;
    }
    function pass(id, on, o) {
      var s = AC[id]; if (!s) s = AC[id] = { x: on ? 0 : o.a, h: on ? 0 : 1, on: on, w: 99 }; if (s.on !== on) { s.on = on; s.w = 0; } s.w += k.dt; if (snw && on && s.x === o.a) s.w = M.min(s.w, (o.di || 0) * 0.55); var go = s.x === o.a ? on && s.w >= (o.di || 0) : s.x !== 0 || (!on && o.rdy !== false), n = s.x + (o.v || 26) * k.dt;
      if (s.x === 0) s.h = clamp(s.h + (go ? 1 : -1) * k.dt * 3.5, 0, 1); if (go && s.h >= 1) { if (s.x < 0 && n >= 0 && on) n = 0; s.x = n >= o.b ? o.a : n; } s.out = s.x === o.a; return s;
    }
    function run(id, on, o) {
      var s = AC[id], up = o.v > 0, A0 = up ? o.lo : o.hi, B0 = up ? o.hi : o.lo; if (!s) s = AC[id] = { p: on && !o.w0 ? o.p0 : null, w: o.w0 || 0, on: on, v: M.abs(o.v), b: 0 }; if (s.on !== on) { s.on = on; if (on) s.w = o.di || 0; else if (s.p !== null) s.hy = clamp(M.abs(B0 - s.p) / 4.6, 15, 32); s.b = 0; }
      if (s.p === null) { if (on) { s.w -= k.dt; if (snw && up) s.w = M.max(s.w, (o.di || 0) * 0.45); if (s.w <= 0) { s.p = A0; s.b = s.nw ? 0 : M.abs(o.p0 - A0) * 0.85; s.nw = 1; s.v = s.b ? 19 : M.abs(o.v); } } else s.nw = 0; } else { var sp = on ? (s.b > 0 ? M.max(19, M.abs(o.v)) : M.abs(o.v)) : M.max(M.abs(o.v), s.hy || 20); s.v += (sp - s.v) * (1 - M.exp(-k.dt * 3)); s.p += (up ? 1 : -1) * s.v * k.dt; s.b -= s.v * k.dt; if (up ? s.p >= B0 : s.p <= B0) { if (on && !o.gap) s.p += A0 - B0; else { s.p = null; s.w = o.gap || 0; } s.nw = on ? 1 : 0; } }
      return s.p;
    }
    function haul(id, on, o) {
      var s = AC[id], V = (o.v || 30) * k.dt; if (!s) s = AC[id] = { x: on ? 0 : o.out, q: o.out, l: 0, f: 1, d: 1, on: on, w: 99 }; if (s.on !== on) { s.on = on; s.w = 0; } s.w += k.dt; if (snw && on && s.x === o.out && o.out < 0 && !o.sf) s.w = M.min(s.w, (o.di || 0) * 0.55); var at = s.x === s.q, tg = null, one = o.out > 0 ? 1 : -1;
      if (on) { if (s.x !== 0) tg = s.x === o.out && s.w < (o.di || 0) ? null : 0; else if (s.q !== o.out && s.l <= 0) tg = o.out; } else if (s.x !== o.out) tg = !at ? (s.w < (o.de || 0) && s.q === o.out ? null : s.x) : s.l >= 1 && o.rdy !== false ? o.out : null;
      var carry = at && s.x !== o.out && !(on && s.x === 0); s.l = clamp(s.l + (carry || (at && s.x !== 0) ? 1 : -1) * k.dt * 5, 0, 1); if (tg !== null) { var dir = tg > s.q ? 1 : -1; if (s.q === o.out) s.f = dir; turn(s, dir); if (M.abs(s.f - dir) < 0.5) { var n = M.abs(tg - s.q) <= V ? tg : s.q + dir * V; if (at && (carry || s.x !== 0)) s.x = n; s.q = n; } } else turn(s, -one); 
      s.out = s.x === o.out; s.at = s.x === s.q && !s.out; return s;
    }
    /* a drop, flake or leaf decides once per fall whether it falls at all: weather builds and thins piece by piece */
    function lat(id, i, n, p) { var q = st.lt || (st.lt = {}); q = q[id] || (q[id] = { n: [], v: [] }); if (q.n[i] !== n) { q.n[i] = n; q.v[i] = p > 0.995 || p > 0.03 + 0.94 * hsh(i * 4.7 + 0.3); } return q.v[i]; }
    function prc(g) { var q = st.pr || (st.pr = {}), on = page === g; if (q[g] === undefined) q[g] = on ? 1 : 0; q[g] = clamp(q[g] + (on ? k.dt / 11 : -k.dt / 8), 0, 1); return smooth01(q[g], 0.24, 1); }
    var pR = prc('R'), pD = prc('D'), pH = prc('H'), pE = prc('E'), pN = prc('N'), pS = prc('S'), pW = prc('W');
    function gate() { return 1; } function en() { return 1; }
    var lS = sl2('cS', page === 'S' ? 1 : 0, 0.5), lR = sl2('cR', page === 'R' ? 1 : 0, 0.5), lN = sl2('cN', page === 'N' ? 1 : 0, 0.5), lO = sl2('cO', page === 'O' ? 1 : 0, 0.5), lW = sl2('cW', page === 'W' ? 1 : 0, 0.5), lP = sl2('cP', page === 'P' ? 1 : 0, 0.5), lF = sl2('cFo', page === 'F' ? 1 : 0, 0.5), lD = sl2('cD', page === 'D' ? 1 : 0, 0.5), lH = sl2('cH', page === 'H' ? 1 : 0, 0.5), lE = sl2('cE', page === 'E' ? 1 : 0, 0.5), lG = sl2('cG', page === 'G' ? 1 : 0, 0.5), lC = M.max(0, 1 - lS - lR - lN - lO - lW - lP - lF - lD - lH - lE - lG);
    function grd(n, v) { if (z[n] === undefined) z[n] = v; z[n] += (v - z[n]) * (1 - M.exp(-k.dt * 0.4)); return z[n] > 0.995 ? 1 : z[n] < 0.012 ? 0 : z[n]; }
    var nR = grd('nR', lR), nD = grd('nD', lD), nE = grd('nE', lE), nS = grd('nS', lS);
    var dayU = clamp((k.el + 0.2) / 0.75, 0, 1); k.d *= 1 - 0.45 * wk1; dayU *= 1 - 0.45 * wk1; k.d = lerp(k.d, dayU * (1.0 * (lP + lH) + 0.9 * lF + 0.76 * lD + 0.84 * lE + 0.34 * lG) / M.max(0.001, lP + lH + lF + lD + lE + lG), lP + lH + lF + lD + lE + lG);
    /* one soft far flash at a time, six seconds or more apart */
    var gfn = M.floor(t / 7.6), gfv = t - gfn * 7.6 - hsh(gfn) * 1.4 - 1, gfl = lG * (gfv < 0 ? 0 : gfv < 0.18 ? gfv / 0.18 : M.exp(-(gfv - 0.18) * 2)), gfx = 18 + hsh(gfn * 3.1) * 92; k.fl = k.fl * lS + gfl * 0.5;
    /* partly: cloud shadows wander across the square */
    function shade(x9) { var s9 = 0; for (var n9 = 0; n9 < 2; n9++) { var c9 = (st.c * 5.5 + n9 * 88 + 30) % 176 - 30; s9 = M.max(s9, 1 - smooth01(M.abs(x9 - c9), 16 - n9 * 5, 23 - n9 * 5)); } return s9; }
    var wS = lS, wR = lR, wN = lN, wO = lO, wC = lC, wW = lW;
    /* counter places: 0 the drink, 1 the middle, 2 the left; each is cleared before it is laid, one after another */
    var LAY3 = { C0: ['iced', 'croissant', ''], C1: ['wine', 'pasta', ''], C2: ['cup', '', 'cat'], P0: ['jug', 'biscuits', ''], P1: ['wine', 'tealight', ''], P2: ['cup', 'book', 'cat'], W0: ['cup', 'cake', ''], W1: ['tea', 'tealight', ''], W2: ['cup', '', 'cat'], O0: ['cup', 'news', ''], O1: ['cup', 'pasta', ''], O2: ['cup', 'tealight', 'cat'], F0: ['cup', 'book', ''], F1: ['mug', 'tealight', ''], F2: ['cup', 'book', 'cat'],
      R0: ['mug', '', 'brolly'], R1: ['cup', 'pasta', 'brolly'], R2: ['cup', 'tealight', 'brolly'], D0: ['', 'bucket', ''], D1: ['', 'bucket', ''], D2: ['', 'bucket', 'cat'], H0: ['tea', '', ''], H1: ['wine', 'bread', ''], H2: ['cup', '', 'cat'], E0: ['soup', 'bread', ''], E1: ['soup', 'tealight', ''], E2: ['mug', 'book', 'cat'], N0: ['cocoa', 'mittens', ''], N1: ['cocoa', 'mittens', ''], N2: ['cocoa', 'tealight', 'cat'], G0: ['cup', 'torch', 'cat'], G1: ['cup', 'torch', 'cat'], G2: ['cup', 'tealight', 'cat'], S0: ['cup', 'candle', ''], S1: ['cup', 'candle', ''], S2: ['cup', 'candle', 'cat'] }[pgt], sl = st.sl || (st.sl = LAY3.map(function (q) { return { id: q }; })), HS = [];
    for (i = 0; i < 3; i++) { var qs = sl[i], wt = LAY3[i]; if (i === 2 && wt === 'cat') wt = ''; if (qs.id !== wt && (qs.id === '' || !AC['slot' + i] || AC['slot' + i].out && AC['slot' + i].q === AC['slot' + i].x)) { qs.id = wt; if (AC['slot' + i]) { AC['slot' + i].on = false; } } HS[i] = haul('slot' + i, qs.id === wt && qs.id !== '', i < 2 ? { out: 36, v: 46, di: 1.2 + i * 1.1, de: 0.6 + i * 1.1 } : { out: -32, v: 40, di: 2, de: 1, sf: 1 }); }
    function it(id) { for (var n = 0; n < 3; n++) if (sl[n].id === id && !HS[n].out) return 1; return 0; }
    /* gusts cross the street from the left every few seconds with lulls between */
    var gst = clamp(wnd / 28, 0, 1.35); st.gu = (st.gu === undefined ? 0.25 : st.gu) + k.dt / 4.8;
    function gust(x) { var n = M.floor(st.gu), s2 = 0, j2; for (j2 = 0; j2 < 2; j2++) { var u2 = (st.gu - n + j2) * 150 - 40, d2 = (x - u2) / (x > u2 ? 22 : 44); s2 += M.exp(-d2 * d2) * (0.75 + 0.35 * hsh(n - j2 + 7)); } return gst * (0.3 + 0.8 * M.min(1, s2)); }
    function grow(n, on, up, dn) { if (z[n] === undefined) z[n] = on ? 1 : 0; z[n] = clamp(z[n] + (on ? k.dt / up : -k.dt / dn), 0, 1); return z[n]; }
    var gF = grow('gF', page === 'R', 22, 12), gM = z.gM === undefined ? (z.gM = page === 'N' ? 1 : 0) : z.gM, gI = grow('gI', page === 'N', 26, 16), gP = sl2('gP', sl[1].id === 'candle' && HS[1].x < 14 ? 1 : 0, 1.6), gD = grow('gD', page === 'D', 18, 9), gH = grow('gH', page === 'H', 26, 10), gE = grow('gE', page === 'E', 12, 8);
    var nn = 1 - clamp((k.el + 0.3) / 0.6, 0, 1), du = k.duskF * (1 - 0.5 * wO - 0.4 * wR), SN = clamp(k.sa * 1.8, 0, 1) * grd('snm', sl2('sn', page === 'N' ? 1 : page === 'E' ? 0.34 : 0, 0.5));
    /* own light for each day: warm sun, pearl, teal and amber, rose snow-light, slate */
    function blend(p) { var r = [0, 0, 0], n; for (n = 0; n < 3; n++) r[n] = p[0][n] * wC + p[1][n] * wO + p[2][n] * wR + p[3][n] * wN + p[4][n] * lS + p[5][n] * lW + p[6][n] * lP + p[7][n] * lF + p[8][n] * lD + p[9][n] * lH + p[10][n] * lE + p[11][n] * lG; return r; }
    var LT = blend([[1.05, 1.0, 0.93], [0.97, 0.98, 1.0], [0.56, 0.7, 0.78], [1.0, 0.95, 1.0], [0.42, 0.47, 0.6], [1.08, 1.0, 0.9], [1.08, 1.04, 0.96], [0.94, 0.95, 0.96], [0.62, 0.7, 0.9], [0.86, 0.96, 1.12], [0.8, 0.76, 0.76], [0.5, 0.44, 0.74]]), LA = blend([[1.06, 1.0, 0.94], [1.02, 0.99, 0.97], [1.0, 0.95, 0.92], [1.03, 0.97, 0.97], [0.86, 0.8, 0.82], [1.06, 1.0, 0.95], [1.06, 1.02, 0.97], [0.96, 0.94, 0.94], [0.98, 0.96, 1.02], [1.0, 1.0, 1.06], [0.96, 0.92, 0.92], [0.84, 0.74, 0.96]]), NT = blend([[1, 1, 1], [1.05, 1.02, 1.05], [0.8, 0.95, 1.05], [1.25, 1.2, 1.2], [0.6, 0.62, 0.75], [1.05, 1.08, 1.15], [1.2, 1.2, 1.2], [1.05, 1.02, 1.0], [0.95, 1.05, 1.15], [1.15, 1.25, 1.3], [1.05, 0.98, 0.95], [0.95, 0.8, 1.15]]), m1 = {}, m2 = {};
    /* a bank of fog with thick and thin places drifting through it */
    var FC = mix(mix('#d6dade', '#9c9894', k.duskF), '#343a4e', k.nightF);
    function fogs(al, sd, ya, yb) { for (var yy = ya; yy < yb; yy++) for (var xx = 5; xx < 123; xx += 2) { var v9 = al * lF * (0.86 + 0.2 * M.sin(xx * 0.05 + sd * 2 + t * 0.14) * M.sin(yy * 0.13 - t * 0.06 + sd) + 0.12 * M.sin(xx * 0.021 - t * 0.09 + yy * 0.06 + sd)); hl(xx, yy, 2, FC, M.min(0.97, v9)); } }
    /* evening and night of each weather: what little light the sky still gives, C O R N S W P F D H E G */
    var AK = blend([[0.34, 0.52, 0.8], [0.44, 0.54, 0.68], [0.25, 0.4, 0.52], [0.46, 0.64, 1.0], [0.24, 0.27, 0.36], [0.36, 0.5, 0.56], [0.5, 0.52, 0.62], [0.6, 0.6, 0.66], [0.24, 0.32, 0.56], [0.46, 0.46, 0.6], [0.46, 0.52, 0.57], [0.3, 0.25, 0.54]]), AN = blend([[0.17, 0.26, 0.52], [0.2, 0.25, 0.38], [0.11, 0.21, 0.32], [0.3, 0.44, 0.84], [0.12, 0.15, 0.24], [0.13, 0.27, 0.42], [0.22, 0.27, 0.54], [0.32, 0.36, 0.5], [0.13, 0.18, 0.38], [0.2, 0.28, 0.5], [0.25, 0.31, 0.4], [0.2, 0.17, 0.46]]);
    function tone(col, li, wm) { var q = C(col), lum = q[0] * 0.3 + q[1] * 0.55 + q[2] * 0.15, r = [0, 0, 0], n, v, g, ww = [1, 0.8, 0.62]; for (n = 0; n < 3; n++) { v = q[n] * li[n] * wd1; if (wd1 < 1) { g = lerp(q[n], lum, 0.3); v += wk1 * (g * lerp(AK[n], ww[n] * 0.8, wm) + [5, 9, 20][n]) + wn1 * (g * lerp(AN[n], ww[n] * 0.62, wm) + [4, 7, 20][n]); } r[n] = clamp(M.round(v), 0, 255); } return r; }
    function T(h) { return m1[h] || (m1[h] = tone(h, LT, 0)); }                              /* the street */
    function A(h) { return m2[h] || (m2[h] = tone(h, LA, 0.42 + 0.22 * wn1)); }        /* people and bright things */
    /* sky: one plain sweep of light per day */
    var DS = k.ov < 0.001 ? (st.ds || (st.ds = skyAt(0.72))) : wd1 === 1 ? k.sky : [0, 1, 2].map(function (n) { return mix(skyAt(0.72)[n], k.sky[n], k.ov); }), S0 = blend([mix(mix(DS[0], '#1b4a94', k.duskF), '#081038', k.nightF), mix(mix('#b9c4d6', '#5a687c', k.duskF), '#1a2032', k.nightF), mix(mix('#4c7288', '#223c54', k.duskF), '#0a1826', k.nightF), mix(mix('#d9d6ec', '#2448a0', k.duskF), '#122058', k.nightF), mix(mix('#363e5c', '#181e30', k.duskF), '#06080e', k.nightF), mix(mix('#3488ec', '#125470', k.duskF), '#06202e', k.nightF), mix(mix('#2c8cf4', '#3c78a8', k.duskF), '#101648', k.nightF), mix(mix('#e2e6ec', '#646a76', k.duskF), '#282c3e', k.nightF), mix(mix('#5c6c98', '#1a2646', k.duskF), '#080c22', k.nightF), mix(mix('#7c9cd4', '#363e58', k.duskF), '#10163a', k.nightF), mix(mix('#949ca8', '#5c666c', k.duskF), '#1e242c', k.nightF), mix(mix('#2c2c70', '#1e184c', k.duskF), '#0a082c', k.nightF)]), S1 = blend([mix(mix(DS[2], '#9cdccc', k.duskF), '#24407c', k.nightF), mix(mix('#efeae6', '#8a949c', k.duskF), '#323a54', k.nightF), mix(mix('#a8ccc8', '#3c6470', k.duskF), '#1a384a', k.nightF), mix(mix('#ffe8de', '#a4ccf8', k.duskF), '#5478c4', k.nightF), mix(mix('#f0e8a4', '#54503c', k.duskF), '#1c2430', k.nightF), mix(mix('#c8f0ff', '#f4a83c', k.duskF), '#1a5468', k.nightF), mix(mix('#dcf6ff', '#ffb878', k.duskF), '#4058a0', k.nightF), mix(mix('#f4f0e8', '#b4a088', k.duskF), '#44485a', k.nightF), mix(mix('#b0bcd8', '#304c78', k.duskF), '#182850', k.nightF), mix(mix('#f0f8ff', '#ffcc60', k.duskF), '#2c4c80', k.nightF), mix(mix('#ccc0b4', '#8c9a9c', k.duskF), '#3a4650', k.nightF), mix(mix('#a074bc', '#5c3478', k.duskF), '#32205c', k.nightF)]);
    for (y = 2; y < 40; y++) hl(4, y, 120, mix(S0, S1, clamp((y - 3) / (20 - 12 * wS), 0, 1)));
    /* evening: the last of the sun is low behind us on the left; what the sky keeps of it is different every time */
    if (wk1 > 0.02) { var so = wk1 * lO; for (y = 13; y < 19; y++) hl(4, y, 120, '#ffe8a8', so * [0.15, 0.6, 0.95, 0.7, 0.3, 0.1][y - 13]); if (lH > 0.02) for (x = 4; x < 124; x++) { y = 8 + M.sin(x * 0.07) * 1.4 + M.sin(x * 0.19 + 1) * 0.8; vl(x, 0, M.round(y), '#3a3e58', wk1 * lH); vl(x, M.round(y), 1, '#ff9850', wk1 * lH); } if (lC > 0.02) for (y = 11; y < 20; y++) hl(4, y, 120, '#ffd8a0', wk1 * lC * 0.5 * (1 - M.abs(y - 16) / 5)); }
    /* night: a moon on the left, over the low roof */
    var mo = wn1 * (lC + lP + lW + 0.8 * lN + lH * 0.7) * (1 - 0.0); if (mo > 0.02 && !W3.strip) { y = M.round(8 + (1 - wn1) * 14); disc(16, y, 5, '#8ca4e8', mo * 0.2); disc(16, y, 3, '#fff6dc', mo); px(15, y - 1, '#e0d8c8', mo); px(17, y + 1, '#e0d8c8', mo); }
    if (wC + wW > 0.02) wStars({ el: k.el, su: wC + wW, t: t }, 4, 16, 26, 31); if (wC > 0.02) { wStars({ el: k.el, su: 0, t: t }, 4, 16, 26, 31); if (!W3.strip) { x = M.round((k.dr * 0.8 + 18) % 170 - 28); sprite(CL.L, { '#': mix(mix('#ffffff', '#6c80b4', k.duskF), '#4458a0', k.nightF), s: mix(mix('#c4d4ee', '#ffb888', k.duskF), '#8ca4e4', k.nightF) }, x, 6, false, wC); } }
    if (!W3.strip) {
      if (wO > 0.02) { x = k.dr * 0.5; for (i = 0; i < 2; i++) for (j = 0; j < 118; j++) { var sv = M.sin(j * 0.05 + x * 0.05 + i * 2.6); if (sv > -0.2) vl(5 + j, 6 + i * 5 + M.sin(j * 0.03 + i) * 1.5, sv > 0.5 ? 2 : 1, i ? '#ffffff' : mix(S0, '#5a6488', 0.35), wO * (i ? 0.4 : 0.5) * M.min(1, (sv + 0.2) * 1.4)); } }
      if (wW > 0.02) { /* two long torn wisps racing */ var wcl = mix(mix('#ffffff', '#ff9450', k.duskF), '#5c90a8', k.nightF); for (i = 0; i < 2; i++) { var wl0 = [58, 34][i], wx0 = (k.dr * (1.1 - i * 0.3) + i * 90 + 20) % 210 - 60; for (j = 0; j < wl0; j++) { var wt = j / wl0, th2 = M.sin(M.pow(wt, 1.7) * PI) * [4, 2.6][i] + M.sin(j * 0.5) * 0.5; if (th2 > 0.4) vl(wx0 + j, M.round([9, 5][i] - wt * 3 - th2 * 0.6), M.round(th2), wcl, wW * (0.55 + 0.4 * wt)); } } }
      if (wS > 0.02) for (x = 4; x < 124; x++) { /* one shelf of storm, thick over the left, thinning to a torn edge */ y = 23 - (x - 4) * 0.2 + M.sin(x * 0.06 + t * 0.05) * 1.6; var sf = k.fl * 0.6 * M.max(0, 1 - M.abs(x - k.s.lx) / 40); vl(x, 0, M.round(y), mix(mix(S0, '#141a34', 0.35), '#c8ccf8', sf), wS); vl(x, M.round(y), 2, mix(mix(S0, S1, 0.3), '#d8dcff', sf), wS); }
    }
    if (lP + lC + lF * 0 > 0.02 && lP > 0.02) { wStars({ el: k.el, su: lP, t: t }, 4, 16, 26, 31); if (!W3.strip) { /* two flat-bottomed fair clouds, one long, one small */ var pcl = mix(mix('#ffffff', '#8c80b8', k.duskF), '#7484c8', k.nightF), pcs = mix(mix('#c0d4f0', '#ffc078', k.duskF), '#b4c4f4', k.nightF); for (i = 0; i < 2; i++) { var pw9 = [46, 22][i], px9 = (st.c * [2.6, 1.7][i] + [16, 96][i]) % 180 - 46, pb9 = [10, 8][i]; for (j = 0; j < pw9; j++) { var pu9 = j / pw9, ph9 = [2.8, 2][i] * M.pow(M.sin(PI * M.pow(pu9, 0.7)), 0.45) + [3.4, 1.4][i] * M.exp(-M.pow((pu9 - [0.34, 0.6][i]) * 6.5, 2)) + [1.6, 0][i] * M.exp(-M.pow((pu9 - 0.62) * 9, 2)); vl(px9 + j, pb9 - ph9, ph9, pcl, lP); if (ph9 > 1.4) vl(px9 + j, pb9 - 1, 1, pcs, lP); } } } }
    if (lG > 0.02) { wStars({ el: -1, su: lG * 0.5, t: t }, 4, 14, 10, 77); halo(M.round(gfx), 12, 54, '#e0c0ff', gfl); if (gfl > 0.03 && !W3.strip) { var bxx = gfx; for (y = 2; y < 24; y++) { bxx += (hsh(gfn * 7 + (y >> 1)) - 0.5) * 2.4; rect(bxx, y, y < 12 ? 2 : 1, 1, '#fff8ff', M.min(1, gfl * 1.3)); } } }
    /* the rainbow stands opposite the sun, which is behind us */
    if (st.rb !== undefined) { st.rb += k.dt; if (!/[CPW]/.test(page) || k.el < -0.05) st.rx = (st.rx || 0) + k.dt / 5; else st.rx = 0; if (st.rb > 95 || st.rx >= 1) st.rb = undefined; }
    var rbA = st.rb === undefined ? 0 : smooth01(st.rb, 6, 13) * (1 - smooth01(st.rb, 84, 94)) * (1 - (st.rx || 0));
    function bow(al) { if (al < 0.02) return; for (var n = 0; n < 6; n++) { var rad = 49 - n, col = ['#ff6868', '#ffa850', '#ffe868', '#70dc80', '#60b0ff', '#b080f0'][n]; for (var bx8 = 5; bx8 < 123; bx8++) { var q8 = rad * rad - (bx8 - 78) * (bx8 - 78); if (q8 <= 0) continue; var y8 = 53 - M.sqrt(q8), q7 = (rad - 1) * (rad - 1) - (bx8 - 78) * (bx8 - 78), y7 = q7 > 0 ? 53 - M.sqrt(q7) : 41; if (y8 < 40) vl(bx8, M.round(y8), M.max(1, M.min(40, M.round(y7)) - M.round(y8)), col, al); } } }
    bow(rbA * 0.75);
    /* bell tower: the landmark behind the roofs */
    var BT = mix(T('#c89c94'), S1, 0.3); rect(60, 9, 9, 26, BT); vl(67, 9, 26, scl(BT, 0.88)); vl(68, 9, 26, scl(BT, 0.88)); rect(59, 8, 11, 2, mix(BT, '#ffffff', 0.25)); for (i = 0; i < 5; i++) hl(62 - (i >> 1), 3 + i, 5 + (i >> 1) * 2, T('#5c8c94')); rect(62, 11, 5, 5, mix(T('#fff6e0'), '#ffe09a', clamp(wk1 + wn1, 0, 1) * (1 - wS))); vl(64, 12, 2, '#4a4060'); hl(64, 13, 2, '#4a4060'); if (SN > 0.05) { hl(62, 2, 5, '#ffffff', SN); hl(59, 7, 3, '#ffffff', SN); hl(67, 7, 3, '#ffffff', SN); }
    /* the row of houses: cornices, shutters, shopfronts */
    var F = [[0, 14, 24, '#8fb4cc', '#5c84a8'], [24, 10, 26, '#dc9c88', '#5a9c94'], [50, 17, 21, '#b0a4d4', '#7c6cac'], [71, 11, 25, '#ecc896', '#c8705c'], [96, 15, 32, '#94c4b4', '#e0a868']], glo = clamp(M.max(L * (1 - k.d * 0.75), 0.55 * lD, 0.5 * lF, 0.9 * lG), 0, 1) * (1 - wS), dimG = mix(T('#bcd4e8'), T('#5c78a0'), 0.4 + 0.4 * wS);
    glo = clamp(M.max(L * (1 - k.d * 0.75), 0.55 * lD, 0.5 * lF, 0.9 * lG), 0, 1) * (1 - wS) * wd1;
    /* the last sun reaches over our own roof and holds the upper floors; the shadow climbs until it goes out */
    var gs1 = clamp(k.duskF * 1.3 - 0.3, 0, 1) * (k.el > 0.12 ? 1 : clamp((k.el + 0.12) / 0.2, 0, 1)) * (lC + lW + lP + lH), gup = (0.12 - k.el) * 46, gT = {}, ph1 = lP / M.max(0.01, lC + lW + lP + lH), WL = 0;
    function G1(h) { if (gT[h]) return gT[h]; var q = C(h), w = [q[0] * 1.08 + 22, q[1] * lerp(0.84, 0.74, ph1) + 4, q[2] * lerp(0.42, 0.56, ph1)]; return (gT[h] = mix(T(h), w.map(function (v) { return M.min(255, M.round(v)); }), gs1)); }
    function TW(h) { return gs1 > 0.01 && y < WL ? G1(h) : T(h); }
    /* people light their rooms one by one and go to bed one by one; shops light up, then the shutters come down */
    var litP = (k.el > 0.12 ? 0.5 * clamp(wk1 * 1.5 - 0.5, 0, 1) : lerp(0.5, 0.27, wn1)) * (1 - lS) + (lG + lN * 0.6) * 0.3 * (1 - wd1), SHU = st.shu || (st.shu = [0, 0, 0, 0, 0]), shL = [0, 0, 0, 0, 0]; if (wd1 === 1) st.shi = st.shi || 1; for (i = 0; i < 5; i++) { var sT = tn === 2 ? (i === 1 ? 0 : 8) : tn === 1 ? (i === 4 || (i === 2 && page === 'W') ? 8 : i === 0 && /[DSG]/.test(page) ? 8 : 0) : 0; if (!st.shi) SHU[i] = sT; else if (st.age > 2 + i * 1.3) SHU[i] += clamp(sT - SHU[i], -k.dt * 2.6, k.dt * 2.6); shL[i] = smooth01(wk1 + wn1, 0.45 + i * 0.09, 0.55 + i * 0.09) * (1 - smooth01(lS, 0.3 + i * 0.1, 0.4 + i * 0.1)) * (1 - SHU[i] / 8); } st.shi = 1;
    for (i = 0; i < 5; i++) {
      var f = F[i], fc = mix(T(f[3]), S1, 0.12 + 0.22 * wN), sh = T(f[4]); rect(f[0], f[1], f[2], 30, fc); WL = [18, 21, 25, 19, 22][i] - gup; if (gs1 > 0.01) { for (y = f[1]; y < WL - 1; y++) hl(f[0], y, f[2], mix(G1(f[3]), S1, 0.05)); for (x = f[0]; x < f[0] + f[2]; x++) { y = M.floor(WL - 1 + (x % 13 < 6 ? 1 : 0) - (x % 13 === 3 ? 2 : 0)); if (y >= f[1]) { vl(x, M.max(f[1], M.floor(WL - 3)), M.max(0, y - M.max(f[1], M.floor(WL - 3))), G1(f[3])); } } fc = f[1] < WL ? G1(f[3]) : fc; } hl(f[0], f[1], f[2], mix(fc, '#ffffff', 0.35)); hl(f[0], f[1] + 1, f[2], scl(fc, 0.85));
      if (i % 2) for (x = f[0]; x < f[0] + f[2] - 4; x += 9) { { rect(x + 3, f[1] - 2, 2, 2, scl(fc, 0.8)); if (mo > 0.02) vl(x + 3, f[1] - 2, 2, '#a4b8f0', mo * 0.7); } if (mo > 0.02) { hl(f[0], f[1], f[2], '#8ca4e4', mo * 0.6); vl(f[0], f[1], 26, '#7c94dc', mo * 0.3); } }
      for (y = f[1] + 4, j = 0; y < 27; y += 8, j++) for (x = f[0] + 4; x < f[0] + f[2] - 4; x += 8) { var hs = hsh(x * 3 + y), on = hs < 0.3 + 0.6 * wN + 0.35 * wR + 0.6 * lG + 0.3 * lD, wc = mix(dimG, '#ffc860', on ? glo * 0.9 : 0), h8 = hsh(x * 7.3 + y * 3.1); if (gs1 > 0.01 && y < WL - 2) wc = mix(wc, h8 < 0.5 ? '#fff0a8' : '#ffb868', gs1 * 0.8); else if (h8 < litP) wc = ['#ffc860', '#ffa850', '#ffe49c'][(x + j) % 3]; rect(x, y, 3, 5, wc); sh = TW(f[4]); vl(x - 1, y, 5, sh); vl(x + 3, y, 5, sh); if (lG > 0.05 && on && hs < 0.75) { /* somebody at the window */ var hd9 = '#3c2850'; var up9 = M.round(5 * (1 - smooth01(lG, 0.2 + hs, 0.4 + hs))), cy9 = clip.y1; clip.y1 = y + 5; y += up9; if (hs < 0.25) { rect(x + 1, y + 2, 2, 3, hd9); } else if (hs < 0.5) { rect(x, y + 1, 2, 2, hd9); hl(x, y + 3, 3, hd9); vl(x + 1, y + 4, 1, hd9); } else { rect(x + 1, y + 3, 1, 2, hd9); px(x, y + 4, hd9); } y -= up9; clip.y1 = cy9; } var bx7 = M.round(5 * smooth01(wC + lP, 0.15 + hs * 0.6, 0.35 + hs * 0.6)); if (bx7 && j) { hl(x - 1, y + 5, bx7, T('#4ca06c')); if (bx7 > 3) px(x + (hs > 0.5 ? 0 : 2), y + 5, A('#ff7090')); } if (SN > 0.05) hl(x - 1, y + 5, 5, T('#ffffff'), SN); }
      if (SN > 0.05) { hl(f[0], f[1] - 1, f[2], T('#ffffff'), SN); hl(f[0], f[1], f[2], T('#ffffff'), SN); if (SN > 0.6) hl(f[0] + 2, f[1] + 1, f[2] - 6, T('#f0f0ff'), SN); }
    }
    for (i = 0; i < 5; i++) { x = [3, 28, 53, 74, 101][i]; var sw2 = [17, 18, 14, 18, 20][i], op = [0, 1, 0, 1, 1][i]; rect(x, 31, sw2, 8, mix(T('#4c6c8c'), '#ffcc70', M.max(glo * 0.85, shL[i] > 0 ? smooth01(wk1 + wn1, 0.45 + i * 0.09, 0.55 + i * 0.09) * (1 - lS) * 0.92 : 0))); if (SHU[i] > 0.4 && wd1 < 1 || SHU[i] > 0.4) for (y = 0; y < M.round(SHU[i]); y++) hl(x, 31 + y, sw2, T(y % 2 ? '#7c8ca4' : '#5c6c88')); rect(x, 29, sw2, 2, T(F[i][4])); vl(x + (sw2 >> 1), 31, 8, T(F[i][4])); }
    /* the green awning and the baker's hanging sign are always there; only the wind changes them */
    var awC = [A('#4ca088'), A('#ffe8d0')], awS = [scl(awC[0], 0.84), scl(awC[1], 0.84)]; for (x = 0; x < 24; x++) { var afw = x / 23, agw = wW * gust(27 + x) + wS * 1.1, afy = 26 - agw * afw * 2.4 + M.sin(t * 5.2 - x * 0.42) * 2.2 * afw * agw; vl(26 + x, M.round(afy), 5, awC[(x >> 2) % 2]); if (x % 4 !== 3 || agw > 0.3) vl(26 + x, M.round(afy) + 5, 1, awS[(x >> 2) % 2]); }
    var sga = 0.9 * wW * gust(58) + M.sin(t * 2.6) * (0.03 + 0.16 * wW + 0.4 * wS), sgx = 58 + M.sin(sga) * 6, sgy = 25 + M.cos(sga) * 3; hl(53, 23, 8, T('#4c4870')); vl(53, 21, 5, T('#4c4870')); line(56, 24, sgx - 2, sgy, T('#4c4870')); line(60, 24, sgx + 2, sgy - M.sin(sga) * 3, T('#4c4870')); for (i = -3; i <= 3; i++) vl(M.round(sgx + i), M.round(sgy - i * M.sin(sga) * 0.8), 5, mix(i === -3 || i === 3 ? A('#c8783c') : A('#ffdc80'), i === -3 || i === 3 ? '#101c38' : '#1c3454', 1 - wd1)); hl(M.round(sgx - 1), M.round(sgy) + 2, 3, mix(A('#c8783c'), '#8cb8c8', 1 - wd1));
    /* sunlight: the shadow of our own roofline climbs the houses opposite */
    bow(rbA * 0.22);
    var sun = (wC + wW + lP) * clamp((k.el - 0.1) * 2, 0, 1); if (sun > 0.02) for (x = 5; x < 123; x++) { y = 29 + (x % 47 < 20 ? 0 : 4) - (x % 47 > 31 && x % 47 < 36 ? 3 : 0); vl(x, y, 40 - y, '#4858a8', 0.2 * sun); }
    /* pavement, road, rails */
    var rd = mix(T('#a0a4c0'), T('#f4f4ff'), SN), pv = mix(T('#e2cdb8'), T('#ffffff'), SN); rect(4, 39, 120, 2, mix(pv, '#ffffff', 0.15)); rect(4, 41, 120, 5, rd); rect(4, 46, 120, 6, pv); hl(4, 46, 120, scl(pv, 0.88)); hl(4, 42, 120, scl(rd, 0.84), 1 - SN * 0.6); hl(4, 44, 120, scl(rd, 0.84), 1 - SN * 0.6);
    if (sun > 0.02) for (i = 0; i < 6; i++) vl(9 + i * 22, 47, 5, scl(pv, 0.93), sun);
    if (wd1 < 1) { for (i = 0; i < 5; i++) if (shL[i] > 0.02) { x = [3, 28, 53, 74, 101][i] + [17, 18, 14, 18, 20][i] / 2; spill(x, [17, 18, 14, 18, 20][i] / 2, shL[i] * (wR + nD > 0.3 ? 1.5 : 1.25)); }
      /* long shadows of the posts: away from the low sun, then away from the moon */ a = M.max(mo * 0.5, gs1 * 0.35); if (a > 0.02) [47, 107].forEach(function (q) { for (y = 46; y < 52; y++) hl(q + 2 + (y - 46) * 3, y, 4, '#0c1434', a); }); }
    if (lF > 0.02) { fogs(0.72, 0, 3, 45); for (y = 26; y < 45; y++) hl(4, y, 120, FC, lF * 0.34 * M.sin((y - 25) / 20 * PI)); }
    /* flood, slush */
    if (nD > 0) { var fw9 = M.round(47 - gD * 3 * nD); for (y = fw9; y < 52; y++) hl(4, y, 120, mix(T('#88a4c8'), T('#5878a8'), (y - fw9) / 7), nD); for (i = 0; i < 20; i++) { x = (hsh(i) * 130 + st.c * (12 + (i % 3) * 4)) % 134 - 8; y = fw9 + (i * 3) % (52 - fw9); hl(x, y, 4 + i % 4, '#e8f4ff', nD * 0.5); } [24, 70, 96].forEach(function (gx9, n) { /* gutters let go */ for (y = [11, 12, 16][n]; y < fw9; y++) { var gb9 = M.round(M.sqrt(y - 10) * 0.7), gw9 = 2 + ((y - 10) > 14 ? 1 : 0); hl(gx9 + gb9, y, gw9, '#dcecff', pD * 0.85); if (M.sin(y * 0.45 - t * 7 + n * 2) > 0.3) hl(gx9 + gb9, y, 1, '#ffffff', pD); else px(gx9 + gb9 + 1, y, '#9cbce4', pD * 0.8); } for (i = 0; i < 5; i++) { var gu9 = (t * 1.7 + i * 0.2 + n * 0.3) % 1; rect(gx9 + 4 + (i - 2) * gu9 * 3.4, fw9 - M.sin(gu9 * PI) * (4 + i % 3), 2, 2, '#ffffff', pD * (1 - gu9 * 0.5)); } }); }
    if (nE > 0.02) { for (y = 41; y < 52; y++) hl(4, y, 120, mix(T(y < 46 ? '#a8a4a8' : '#b8b0ac'), T('#8c8484'), (y % 3) / 4), nE); [[14, 47, 15], [50, 49, 12], [88, 47, 17], [70, 43, 12]].forEach(function (q, n) { var pw = q[2]; hl(q[0] - 1, q[1] - 1, pw + 2, T('#f4f6ff'), nE * gE); hl(q[0], q[1], pw, T('#6880a4'), nE); hl(q[0] + 2, q[1] + 1, pw - 3, T('#7c94b8'), nE); hl(q[0] + 1, q[1] + 2, pw - 2, T('#e8ecfa'), nE * gE); var pr = (t * 0.8 + n * 0.3) % 1; hl(q[0] + pw / 2 - pr * 3, q[1] + (n % 2), 1 + pr * 6, '#ffffff', nE * (1 - pr) * 0.8); }); for (i = 0; i < 26; i++) { x = 5 + hsh(i * 3.3) * 116; y = 42 + hsh(i * 7.7) * 9; rect(x, y, 2 + i % 3, 1, i % 4 ? T('#e4e4ee') : T('#7c6c68'), nE); } }
    if (pD > 0.02 && !W3.strip) for (x = 26; x < 50; x++) vl(x, 32, 14, '#e4f0ff', pD * (0.35 + 0.25 * M.sin(x * 1.9 + M.sin(t * 8 + x) * 1.2)));
    if (gE > 0.01) for (x = 26; x < 50; x++) { var ic8 = M.round(gE * (x % 4 === 1 ? 5 + hsh(x) * 4 : x % 4 === 2 ? 2 : 0)); if (ic8) vl(x, 32, ic8, mix(T('#e4f0ff'), '#ffffff', 0.3)); if (x % 8 === 1) { var id8 = (t * 0.7 + hsh(x)) % 1; if (id8 > 0.3) rect(x, 38 + M.pow((id8 - 0.3) / 0.7, 2) * 12, 1, 2, '#ffffff', pE * 0.9); } }
    var LA9 = st.la || (st.la = tn && pgt !== 'C1' ? [1, 1] : [0, 0]), LW = st.lw || (st.lw = [99, 99]), LJ = [0, 0], lgt = AC.lgt; for (i = 0; i < 2; i++) { var want1 = tn ? 1 : 0; if (pgt === 'C1' && LA9[i] < 0.5 && !(lgt && lgt.p === null && st.age > 12)) want1 = lgt && lgt.p !== null && lgt.p > [44, 104][i] ? 1 : 0; else if (st.age < 2.5 + i * 2.2) want1 = LA9[i] > 0.5 ? 1 : 0; LA9[i] = clamp(LA9[i] + (want1 ? k.dt : -k.dt) / 0.7, 0, 1); LJ[i] = M.max(LA9[i], L * wd1, lF, lG, lD * 0.8) * (1 - wS); }
    var LP9 = M.max(LJ[0], LJ[1]);
    /* street lamps */
    [47, 107].forEach(function (lx, n) { var LP9 = LJ[n]; rect(lx, 25, 2, 21, T('#4c5480')); hl(lx - 1, 24, 4, T('#4c5480')); rect(lx - 1, 20, 4, 4, mix(T('#e8f0ff'), '#fff0b0', LP9)); hl(lx - 1, 19, 4, SN > 0.3 ? '#ffffff' : T('#4c5480')); if (LP9 > 0.02) halo(lx + 1, 22, M.round(8 + 3 * wR + 7 * lF), '#ffb050', 0.5 * LP9 * (1 - k.d * 0.7 * (1 - lF))); });
    /* the red tram: x = nose, facing left */
    function tram(tx, al, lamp, plough) {
      if (al < 0.02) return; tx = M.round(tx); var wl = mix(T('#cfe8f6'), '#ffdc8c', lamp), rdm = A('#d4484c'), cm = A('#fae4bc'), dk = T('#4a4a78');
      rect(tx, 21, 62, 20, rdm, al); rect(tx + 1, 19, 60, 2, cm, al); for (var n = 0; n < 6; n++) { rect(tx + 3 + n * 10, 23, 7, 8, wl, al); if (n % 2 === 0) { rect(tx + 5 + n * 10, 27, 3, 4, mix(dk, wl, 0.35), al); rect(tx + 5 + n * 10, 25, 2, 2, mix(dk, wl, 0.35), al); } } rect(tx, 34, 62, 2, cm, al); rect(tx + 1, 39, 60, 2, scl(rdm, 0.7), al); rect(tx + 8, 41, 9, 2, dk, al); rect(tx + 45, 41, 9, 2, dk, al); line(tx + 30, 18, tx + 37, 12, dk, al); hl(tx + 33, 12, 8, dk, al);
      rect(tx - 1, 36, 2, 3, '#fff6c8', al); if (lamp > 0.3) halo(tx, 37, 9, '#ffc860', al * 0.5 * lamp);
      if (SN > 0.05) { rect(tx + 1, 17, 60, 2, T('#ffffff'), al * SN); }
      if (plough > 0.02) { poly([[tx - 7, 45], [tx + 1, 37], [tx + 1, 45]], A('#f0b040'), al * plough); line(tx - 7, 44, tx, 37, A('#fff0c0'), al * plough); for (n = 0; n < 14; n++) { var pu = (t * 1.1 + n / 14) % 1; rect(tx - 7 - pu * (9 + n % 5 * 2), 43 - M.sin(pu * PI) * (5 + n % 4 * 2), 2, 2, '#ffffff', al * plough * (1 - pu)); } }
    }
    if (st.tx === undefined) { st.tx = page === 'S' ? 52 : /[OWDG]/.test(page) ? -90 : page === 'E' || page === 'F' ? 70 : 24; st.pl = page === 'N' ? 1 : 0; st.tw = 9; st.tv = 14; }
    var stay = page === 'S' && st.tx >= 51.5, vg = stay ? M.min(26, (st.tx - 52) * 0.9) : page === 'O' || page === 'D' || page === 'G' || page === 'S' || (page === 'W' && st.age < 5) ? 26 : page === 'F' ? 9 : page === 'E' ? 19 : 15; st.tv += (vg - st.tv) * (1 - M.exp(-k.dt * 2.5)); if (st.tx > -80) st.tx -= M.max(0, stay ? vg : st.tv) * k.dt; else { st.tw -= k.dt; if (page === 'S' || (snw && page === 'E')) st.tw = M.min(st.tw, 0.4); if (!/[ODG]/.test(page) && st.tw <= 0) { st.tx = 134; st.tw = page === 'R' || page === 'E' || page === 'F' ? 4 : 13; st.pl = page === 'N' ? 1 : 0; } }
    var lampT = M.max(L * (1 - k.d * 0.5) * (1 - 0.65 * wn1 * lS), 0.9 * M.max(wS * (1 - 0.6 * wn1), wR, lF, lE * 0.6)); if (st.tx > -72) tram(st.tx, 1, lampT, st.pl);
    if (wS > 0.02) { var nz = M.round(st.tx); for (x = M.max(5, nz - 46); x < nz - 1; x++) { var hw = (nz - x) * 0.16 + 1; vl(x, M.round(38 + (nz - x) * 0.09 - hw), M.round(hw * 2), '#ffe6a0', wS * 0.3 * (1 - (nz - x) / 48)); } }
    if (lE > 0.02 && st.tx > -72 && st.tx < 130) for (i = 0; i < 22; i++) { /* slush thrown up by the wheels */ var su8 = (t * 1.3 + hsh(i)) % 1, sx8 = st.tx + (i % 2 ? 2 : 56) + hsh(i * 3) * 6; rect(sx8 + (i % 2 ? -1 : 1) * su8 * (8 + hsh(i * 5) * 14), 44 - M.sin(su8 * PI) * (4 + hsh(i * 7) * 9) + su8 * 4, i % 3 ? 2 : 3, 2, i % 4 ? T('#eceef8') : T('#9c8c88'), nE * M.min(1, st.tv / 12) * (1 - su8 * 0.6)); }
    var glw = function (x9, y9, r9, a9) { var n9 = smooth01(nn, 0.32, 0.8); if (n9 > 0) halo(x9, y9, r9, '#ffd090', a9 * 0.62 * n9); if (n9 < 1) soft(x9, y9, r9, '#ffd078', a9 * 0.95 * (1 - n9)); };
    if (lF > 0.02) { if (st.tx > -10 && st.tx < 134) {  } fogs(0.5, 2.1, 3, 49); if (st.tx > -10 && st.tx < 134) { disc(M.round(st.tx), 37, 2, '#fffbe4', lF); glw(M.round(st.tx), 37, 16, lF); for (i = 0; i < 6; i++) rect(st.tx + 3 + i * 10, 24, 7, 7, '#ffdc98', lF * 0.35); } [47, 107].forEach(function (q) { rect(q - 1, 20, 4, 4, '#fff4c8', lF); glw(q + 1, 22, 20, lF); }); }
    if (gfl > 0.01) rect(4, 15, 120, 37, '#b0a0ff', gfl * 0.3);
    /* from here on, figures: only the page in play is on stage */
    wC = wO = wR = wN = wS = wW = 1; var H1, H2, on1, mvx;
    /* waiters and helpers: e = which side of them the load is on */
    function porter(s, X, e, kind) { if (s.q === undefined || (s.out && s.q === s.x)) return; var K = [['#ffffff', '#3c3c68', '#e8b48c', '#3c2c40', '#4c4a7c'], ['#fff4e4', '#5c4868', '#ffcfa8', '#b0603c', '#3c8c78'], ['#e0908c', '#4c5c98', '#b87c5c', '#4c3448', '#f0d890'], ['#6c88c8', '#4c4468', '#ffd0b0', '#e8c060', '#e85c50']][kind], X9 = X + s.q, hd = s.at || s.l > 0; fig(X9, 51, { h: [25, 23, 22, 24][kind], d: s.d, co: A(K[0]), lg: A(K[1]), sk: A(K[2]), hr: kind < 3 ? A(K[3]) : null, ht: kind === 3 ? 'wool' : kind === 1 ? 'bun' : 'none', hc: A(kind === 1 ? K[3] : K[4]), st: X9 * 0.5, sd: 3.4, ar: hd ? [[e * 6, 3 - s.l], [e * 5, 5 - s.l]] : [[s.d * 2, 7], null] }, 1); if (kind < 3) rect(M.round(X9) - 3, 40, 7, 6, A(K[4])); }
    /* market day: awnings right across the street, and a flower cart */
    on1 = ON('O0 O1'); st.bu = clamp((st.bu === undefined ? (on1 ? 1 : 0) : st.bu) + (on1 && AC.stl0 && AC.stl0.x === 0 && AC.stl1.x === 0 || (on1 && st.age > 50) ? k.dt : -k.dt) / 1.1, 0, 1); {
      [[7, 32, '#3c9c78', '#ff9a40', '#ffc050'], [90, 31, '#e06058', '#88c050', '#d8405c']].forEach(function (s, n) {
        /* each stall is wheeled in by its keeper, set down, and only then the awning comes out */
        var q = act('stl' + n, on1 || st['ro' + n] > 0 || st.bu > 0, { out: n ? 46 : -46, v: 19, di: 1.4 + n * 0.8 }), rk = 'ro' + n; st[rk] = clamp((st[rk] === undefined ? (on1 ? 1 : 0) : st[rk]) + (on1 && q.x === 0 && q.h === 0 ? k.dt : -k.dt) / 1.1, 0, 1); if (q.out) return; var lf = q.h;
        if (lf > 0) { var wx7 = q.x + s[0] + (s[1] >> 1), ws7 = M.round(M.sin(wx7 * 0.5) * 2.4); limb(wx7, 42, wx7 + ws7, 43 + 7 * lf, A('#4c4a7c')); limb(wx7 - 1, 42, wx7 - 1 - ws7, 43 + 7 * lf, A('#5c5488')); [-10, 10].forEach(function (w7) { var cx7 = M.round(wx7 + w7), cy7 = 43 + M.round(4 * lf); disc(cx7, cy7, 3, T('#5c4a70')); disc(cx7, cy7, 1, T('#c8a878')); px(cx7 + M.cos(wx7 / 3) * 2, cy7 + M.sin(wx7 / 3) * 2, T('#c8a878')); px(cx7 - M.cos(wx7 / 3) * 2, cy7 - M.sin(wx7 / 3) * 2, T('#c8a878')); }); }
        xf(q.x, -2 * lf, null, function () {
        var roll = smooth01(st[rk], 0, 1), X = s[0], w = s[1], kx = X + (w >> 1) + M.round(M.sin(t * 0.5 + n * 2) * 6 * (1 - lf)), b; rect(X + 1, 28, w - 2, 9, mix(T('#6c6c90'), T('#d8c0a8'), 0.25), wO); rect(X + 1, 25, 1, 21, T('#8a6470'), wO); rect(X + w - 2, 25, 1, 21, T('#8a6470'), wO);
        rect(kx - 3, 32, 7, 6, A(n ? '#4c78b8' : '#c85c84'), wO); rect(kx - 1, 28, 4, 4, A('#ffd4b0'), wO); hl(kx - 2, 27, 6, A(n ? '#7c4a3c' : '#fff0d8'), wO);
        for (y = 19; y < 19 + M.round(8 * roll); y++) { var ins = M.round((26 - y) * 0.45); for (x = X - 2 + ins; x < X + w + 2 - ins; x++) { var sp = M.floor((x - X + 2 - ins) / (w + 4 - ins * 2) * 8); px(x, y, sp % 2 ? A('#fff6e8') : A(s[2]), wO); } } if (roll > 0.95) for (x = X - 2; x < X + w + 2; x++) { b = M.floor((x - X + 2) / (w + 4) * 8); vl(x, 27, 1 + ((x + 2) % 4 < 2 ? 1 : 0) + (M.sin(t * 2 + x * 0.3) > 0.7 ? 1 : 0), scl(b % 2 ? A('#fff6e8') : A(s[2]), 0.86), wO); }
        rect(X, 38, w, 8, T('#b87c64'), wO); hl(X, 41, w, T('#9c6458'), wO); for (i = 0; i < w - 3; i += 3) { rect(X + 1 + i, 36 + (i % 2), 2, 2, A(i < w / 2 ? s[3] : s[4]), wO); rect(X + 1 + i, 39, 2, 2, A(i < w / 2 ? s[4] : '#a4cc58'), wO); }
        a = lv('ol' + n, ON('O1') && st.age > 3 + n * 2 ? 1 : 0, 1.5); if (a > 0.02) { LI.push([X + 7 + q.x, 36, 20, 13, a * 1.1], [X + w - 7 + q.x, 36, 20, 13, a * 1.1]); rect(X + 6, 29, 2, 3, '#fff0b0', a); rect(X + w - 8, 29, 2, 3, '#fff0b0', a); halo(X + 7, 31, 13, '#ff9a40', a * 0.55); halo(X + w - 7, 31, 13, '#ff9a40', a * 0.55); }
        });
      });
      if (st.bu > 0)
      /* bunting between the stalls */ for (i = 0; i < 9; i++) { x = 41 + i * 5.6 * smooth01(st.bu, 0, 1); y = 19 + M.sin(i / 8 * PI) * 4 + M.sin(t * 1.6 + i) * 0.7; hl(x, y, M.ceil(5 * st.bu), T('#6c6484'), wO * 0.7); rect(x + 1, y + 1, 3, 2, A(['#ff8a60', '#ffd050', '#60c0b0'][i % 3]), wO); px(x + 2, y + 3, A(['#ff8a60', '#ffd050', '#60c0b0'][i % 3]), wO); }
    }
    /* children and the snowman across the way */
    /* snow that starts at night still gets its snowman: the two are let out once more, with a lantern, and go in when he is done */ if (pgt !== 'N2') st.late = 0; else if (gM < 0.97 || st.tk || st.ht) st.late = 5; else if (st.late > 0) st.late = M.max(0, st.late - k.dt); var kn = tn < 2 || st.late > 0; var snk = st.snk || 0, nN = page === 'N' && (!AC.slump || AC.slump.out), nO = nN && snk < 0.5, hasH = gM > 0.92, hasA = gM > 0.84; if (nO && snk) /* snow again before he is lost: they pack him up again */ st.snk = snk = M.max(0, snk - (st.age > 1 ? k.dt / 8 : 0)); else if (nO) z.gM = gM = M.min(1, gM + (st.age > 11 && tn < 2 ? k.dt / 34 : tn > 1 && st.age > 7 ? k.dt / 24 : 0)); else if (gM > 0 && (snk || ((!hasH || st.ht) && (!hasA || st.tk) || st.age > 8))) { st.snk = snk = snk + k.dt / 4.9; st.pd = M.max(st.pd || 0, smooth01(snk, 0.1, 0.8)); if (snk >= 1) { st.snk = snk = 0; z.gM = gM = 0; st.ht = st.tk = 0; st.bx = undefined; } } else if (!gM && st.pd > 0) st.pd = M.max(0, st.pd - k.dt / 7);
    if (st.pd > 0) { x = M.round(13 * st.pd); hl(42 - x, 49, x * 2, T('#8cacd0')); hl(44 - x, 50, x * 2, T('#7898c4')); hl(38 - (x >> 1), 49, x, T('#c8dcf0')); } {
      var SX = 40, sw3 = '#ffffff', ssh = mix(T('#c0c8f0'), '#ffffff', 0.1), HD = function (X2, Y2, r) { disc(X2, Y2, r, ssh, wN); disc(X2 - 1, Y2 - 1, r - 1, mix(T(sw3), sw3, 0.6), wN); };
      /* he is built, not conjured: each ball swells as snow is packed on, twigs push out, scarf and hat are thrown up to him */
      function gs(a9, b9) { return clamp((gM - a9) / (b9 - a9), 0, 1); }
      {
      if (snk > 0) { /* he goes the way snowmen go: the head shrinks and slides, the middle slumps, all of it settles into a low heap */
        var gone = function (cx, by, rw, h) { if (h < 1) return; for (var q = 0; q < h; q++) { var v = (q + 0.5) / h * 2 - 1, w = M.round(rw * M.sqrt(M.max(0, 1 - v * v * 0.92))); hl(cx - w, by - 1 - q, w * 2 + 1, q < h * 0.25 ? ssh : mix(T(sw3), sw3, 0.6)); px(cx + w, by - 1 - q, ssh); } };
        var m7 = snk, h1 = M.round(lerp(14, 7, smooth01(m7, 0.1, 0.65)) * (1 - smooth01(m7, 0.6, 1)) * gs(0, 0.34)), h2 = M.round(10 * gs(0.38, 0.6) * (1 - smooth01(m7, 0.18, 0.78))), h3 = M.round(8 * gs(0.62, 0.78) * (1 - smooth01(m7, 0, 0.62))), y1 = 51 - h1, y2 = y1 - h2 + (h2 > 3 ? 2 : 0), dx2 = M.round(m7 * 3), dx3 = M.round(m7 * 7);
        gone(SX + dx3, y2 + 1, 4 * M.sqrt(h3 / 8), h3); gone(SX + dx2, y1 + (h2 > 3 ? 2 : 1), lerp(5, 6.5, m7) * M.sqrt(h2 / 10), h2); gone(SX, 51, lerp(7, 12, smooth01(m7, 0, 0.6)) * (1 - 0.55 * smooth01(m7, 0.7, 1)) * M.sqrt(gs(0, 0.34)), h1);
        if (h3 > 3 && hasA) { px(SX + dx3 - 1, y2 - (h3 >> 1), '#30284c'); px(SX + dx3 + 2, y2 - (h3 >> 1), '#30284c'); } for (i = 0; i < 2; i++) if (hasA) { var fy7 = m7 - i * 0.12, by7 = M.min(49, [34, 41][i] + fy7 * fy7 * 60); if (m7 < 0.92) rect(SX - 3 - i * 4 * m7, by7, 2, 1, '#30284c'); }
      } else {
      if (gM > 0) { var r1 = M.round(lerp(1, 7, gs(0, 0.34))); HD(SX, 51 - r1, r1); if (gM > 0.38) { var r2 = M.round(lerp(1, 5, gs(0.38, 0.6))); HD(SX, 39 - r2, r2); } if (gM > 0.62) { var r3 = M.round(lerp(1, 4, gs(0.62, 0.78))); HD(SX, 31 - r3, r3); } }
      if (gM > 0.8) rect(SX - 2, 26, 1, 2, '#30284c', wN); if (gM > 0.82) rect(SX + 1, 26, 1, 2, '#30284c', wN); if (gM > 0.84 && !st.tk) hl(SX, 28, 1 + M.round(3 * gs(0.84, 0.86)), A('#ff8a30'), wN); if (gM > 0.87) rect(SX - 1, 34, 2, 1, '#30284c', wN); if (gM > 0.89) rect(SX - 1, 41, 2, 1, '#30284c', wN);
      if (gM > 0.89 && !st.tk) { var tw3 = gs(0.89, 0.92) * 6; line(SX - 5, 34, SX - 5 - tw3, 34 - tw3 * 0.67, T('#8a5c5c'), wN); line(SX + 5, 34, SX + 5 + tw3, 34 - tw3 * 0.8, T('#8a5c5c'), wN); }
      var sf3 = gs(0.92, 0.955), hf3 = gs(0.955, 0.995), sfx = M.round(lerp(-13, 0, sf3)), sfy = M.round(lerp(8, 0, sf3) - M.sin(sf3 * PI) * 7), hfx = M.round(lerp(-13, 0, hf3)), hfy = M.round(lerp(17, 0, hf3) - M.sin(hf3 * PI) * 9);
      if (st.ht) sf3 = hf3 = 0; if (sf3 > 0) { rect(SX - 5 + sfx, 30 + sfy, 10, 2, A('#e83c50'), wN); rect(SX + 3 + sfx, 32 + sfy, 2, 5, A('#e83c50'), wN); } if (hf3 > 0) { hl(SX - 5 + hfx, 23 + hfy, 11, A('#3c5cb0'), wN); rect(SX - 3 + hfx, 19 + hfy, 7, 4, A('#3c5cb0'), wN); hl(SX - 3 + hfx, 22 + hfy, 7, A('#ffd050'), wN); }
      } }
      var kid = function (X2, base, col, hat, d, hop, act, wp) { var ls9 = M.round(M.sin(wp || 0) * 2), lf9 = M.round(M.max(0, M.cos(wp || PI / 2)) * 1.4); X2 = M.round(X2); base = M.round(base - hop); act = M.round(act); rect(X2 - 3, base - 11, 7, 8, A(col), wN); rect(X2 - 2 + ls9, base - 3, 2, 3 - lf9, A('#4a5088'), wN); rect(X2 + 1 - ls9, base - 3, 2, 3, A('#4a5088'), wN); rect(X2 - 2, base - 16, 5, 5, A('#ffd0b0'), wN); hl(X2 - 3, base - 12, 7, A(hat), wN); rect(X2 - 3, base - 18, 7, 3, A(hat), wN); rect(X2 - 1, base - 20, 2, 2, '#ffffff', wN); px(X2 + d * 2, base - 14, '#30284c', wN); line(X2 + d * 3, base - 9, X2 + d * 7, base - 9 - act, A(col), wN); rect(X2 + d * 7 - 1, base - 10 - act, 2, 2, A('#ffd050'), wN); };
      /* one rolls a ball up beside the snowman and leaves it there, then keeps fetching handfuls to pack on; the other pats and hops */
      var fetch = nN ? kn && st.tk && hasA && !snk : page !== 'N' && hasA && !st.tk && !snk, rk9 = act('redkid', nN && kn && !fetch, { out: fetch ? 52 - (st.rx7 || 65) : 68, v: nN ? 17 : 27, di: 5, d: st.kd || -1 }), far = rk9.h > 0;
      if (fetch && rk9.out) { st.tk = st.tk ? 0 : 1; rk9.c = st.tk; rk9.f = rk9.d = -1; rk9.out = false; } if (rk9.x === 68 || (nO && !st.tk && hasA)) rk9.c = 0; if (rk9.out) st.nc = 0; else if (!far && nO) st.nc = (st.nc || 0) + k.dt; st.nc = st.nc || 0; var ncy = M.floor(st.nc / 15), ru = st.nc / 15 - ncy, goR = ru < 0.5, rx = goR ? lerp(72, 58, smooth01(ru, 0.03, 0.44)) : lerp(58, 72, smooth01(ru, 0.55, 0.96)), roll = ncy ? 1 : smooth01(ru, 0.03, 0.44), kd9 = ru < 0.012 && ncy ? 0 : ru < 0.49 ? -1 : ru < 0.52 ? 0 : ru < 0.985 ? 1 : 0, bX9, bR9 = M.round(lerp(3, 4.4, roll) + M.min(1.6, 0.4 * (ncy + (ru > 0.47 ? 1 : 0)) * (ncy ? 1 : 0)));
      st.kd = kd9; st.rx7 = rx; if (nO && !(ncy || ru > 0.44)) st.bx = lerp(63, 49, roll) + rk9.x; else if (st.bx === undefined && gM > 0) st.bx = 49; bX9 = st.bx; if (far) kd9 = rk9.d;
      if (bX9 !== undefined) { bR9 = M.round(bR9 * (1 - smooth01(snk, 0.05, 0.8))); if (bR9 > 0) { disc(M.round(bX9), 51 - bR9, bR9, T('#e4e8ff'), wN); disc(M.round(bX9) - 1, 50 - bR9, bR9 - 1, mix(T(sw3), sw3, 0.5), wN); var bA9 = bX9 / 3.6; px(M.round(bX9 + M.cos(bA9) * (bR9 - 2)), M.round(51 - bR9 + M.sin(bA9) * (bR9 - 2)), ssh, wN); px(M.round(bX9 - M.cos(bA9) * (bR9 - 2)), M.round(51 - bR9 - M.sin(bA9) * (bR9 - 2)), ssh, wN); } }
      if (!rk9.out) { kid(rx + rk9.x, 51, '#e8586c', '#3ca0b0', kd9, 0, goR ? (ncy ? (ru > 0.44 ? 1 + M.sin(st.nc * 5) : 1) : 0) : 1, (rx + rk9.x - 58) * PI * 6 / 14); if (ncy && goR && ru < 0.46 && kd9 && !far) rect(M.round(rx) - 9, 40, 3, 2, '#ffffff', wN); }
      if (st.yk && nO && !st.ht && hasH) st.yk.c = 0;
      if (!rk9.out && rk9.c) { x = M.round(rx + rk9.x) + kd9 * 7; line(x - 1, 42, x - 3, 33, T('#8a5c5c')); line(x, 42, x + 3, 34, T('#8a5c5c')); hl(x - 1, 40, 4, A('#ff8a30')); }
      /* the small one takes the hat and scarf home, or brings them back */
      var yk = st.yk || (st.yk = { x: page === 'N' && kn ? 20 : -14, f: 1, d: 1 }), ytg = nN ? (!kn ? -14 : st.ht && hasH && !snk ? 31 : 20) : page !== 'N' && hasH && !st.ht && !snk ? 31 : -14; if (yk.x === -14 && nN && st.age < 2.4) ytg = -14; if (yk.x === -14 && ytg === -14) yk.h = 1; if (yk.x === ytg) { if (ytg === 31) { st.ht = st.ht ? 0 : 1; yk.c = st.ht ? (gM > 0.955 ? 2 : 1) : 0; } if (ytg === -14) yk.c = 0; yk.h = 0; if (ytg === 20) turn(yk, 1); } else { var yd = ytg > yk.x ? 1 : -1; if (yk.x === -14) yk.f = 1; turn(yk, yd); yk.h = 1; if (M.abs(yk.f - yd) < 0.5) yk.x = M.abs(ytg - yk.x) <= 20 * k.dt ? ytg : yk.x + yd * 20 * k.dt; }
      if (yk.x > -14) { kid(yk.x, 51, '#f0b040', '#d84870', yk.d, yk.h ? 0 : M.max(0, M.sin(st.c * 3.4) - 0.5) * 4.4, yk.h ? (yk.c ? 6 : 0) : 2.5 + M.sin(st.c * 1.7) * 1.8, yk.h ? yk.x * 1.1 : 0); if (yk.c) { x = M.round(yk.x) + yk.d * 7; if (yk.c > 1) { hl(x - 5, 34, 11, A('#3c5cb0')); rect(x - 3, 30, 7, 4, A('#3c5cb0')); hl(x - 3, 33, 7, A('#ffd050')); } rect(x - 1, 36, 2, 9, A('#e83c50')); } }
    }
    /* walkers; the number, pace and props belong to the day */
    /* passers-by of the rarer kind finish their walk whatever the sky does, only faster */
    function onStage(id, pages, v) { var e9 = evOf(c, id), K9 = st.ek || (st.ek = {}); if (!e9) st['e' + id] = 0; else if (!st['e' + id]) { st['e' + id] = 1; if (K9[id] === undefined && e9.tt < 0.5 && pages.test(page)) K9[id] = -23; } if (K9[id] === undefined) return null; K9[id] += k.dt * (pages.test(page) ? v : 30); if (K9[id] > 140) K9[id] = undefined; return K9[id] === undefined ? null : K9[id]; }
    e = onStage('dogwalker', /[CORN]/, 9); if (e !== null) { x = M.round(e); var w2 = ((x + 60) >> 1) % 2; person(x, 51, 23, A('#c05070'), A('#fff0c8'), x * 0.5, 1, 0, 1); if (pR > 0.02) brolly(x, 23, M.round(2 + 8 * smooth01(pR, 0, 0.3)), A('#ffd050'), 1); line(x + 3, 40, x + 11, 44, A('#ffe0a0'), 1); sprite(['......dd..', 'd.....dddd', 'd....ddddd', '.dddddddd.', '.ddddddd..', w2 ? '.d.d.d.d..' : '..dd..dd..', w2 ? '.d.d.d.d..' : '..dd..dd..'], { d: A('#e8a060') }, x + 9, 44, false, 1); }
    e = onStage('balloons', /[CP]/, 8); if (e !== null) { x = M.round(e); var bs = M.round(M.sin(st.c * 0.9)); person(x, 51, 22, A('#4c7cb8'), A('#fff0c8'), x * 0.5, 1, 0, 1); [[-4, 20, '#ff6a6a'], [2, 17, '#ffd050'], [7, 21, '#6ac8e8']].forEach(function (b) { line(x + 3, 38, x + b[0] + bs, b[1] + 3, A('#fff0e0'), 0.7); disc(x + b[0] + bs, b[1], 3, A(b[2]), 1); }); }
    if (gate('O') > 0.02) {
      for (i = 0; i < 4; i++) { var ps = [4.4, -3.6, 5, -4.2][i], u = run('mk' + i, ON(i === 0 || i === 3 ? 'O0 O1' : 'O0'), { v: ps, lo: -20, hi: 148, p0: ps > 0 ? i * 43 - 20 : 148 - i * 43, di: 1.6 + i * 1.3 }); if (u === null) continue; person(u, 51 + (i % 2), [23, 21, 24, 22][i], A(['#4a68a8', '#a85880', '#c88040', '#5c8c6c'][i]), A(['#e8d8b8', '#f0c050', '#6c4a48', '#d86070'][i]), u * 0.5, wO, 0, ps); rect(M.round(u) + (ps > 0 ? 3 : -6), 42, 4, 4, A('#d8a868'), wO); px(M.round(u) + (ps > 0 ? 4 : -5), 41, A('#70b860'), wO); px(M.round(u) + (ps > 0 ? 5 : -4), 40, A('#70b860'), wO); }
      /* flower cart, wheeled by the flower girl */ H1 = haul('cart', ON('O0'), { out: 78, v: 31, di: 2.6 }); porter(H1, 88, -1, 2); if (!H1.out) xf(H1.x, -H1.l, null, function () { rect(50, 42, 27, 5, A('#4c9c8c'), wO); hl(50, 42, 27, A('#80c8b0'), wO); line(77, 43, 83, 39, T('#6c5470'), wO); ring(56, 48, 3, T('#5c4a70'), wO); ring(71, 48, 3, T('#5c4a70'), wO);
      [[52, 37, '#ff6a80'], [57, 33, '#ffd050'], [61, 37, '#c078e0'], [66, 32, '#ff8a50'], [70, 36, '#ffffff'], [75, 37, '#ff7ab0'], [54, 33, '#ffffff'], [72, 32, '#7c9cf0']].forEach(function (b, n) { var bw2 = M.round(M.sin(t * 1.1 + n) * 0.6); vl(b[0], b[1] + 2, 42 - b[1] - 2, T('#4c9458'), wO); rect(b[0] - 2, b[1] + 3, 4, 2, T('#5cac68'), wO); rect(b[0] - 1 + bw2, b[1] - 1, 3, 3, A(b[2]), wO); px(b[0] + bw2, b[1] - 2, A(b[2]), wO); px(b[0] - 2 + bw2, b[1], A(b[2]), wO); px(b[0] + 2 + bw2, b[1], A(b[2]), wO); px(b[0] + bw2, b[1], A(n % 2 ? '#c87830' : '#ffe890'), wO); });
      if (H1.l > 0) [56, 71].forEach(function (q) { var w7 = H1.x / 3; line(q - M.cos(w7) * 2, 48 - M.sin(w7) * 2, q + M.cos(w7) * 2, 48 + M.sin(w7) * 2, T('#a890b0')); }); });
      var bp = run('cyO', on1, { v: 17.1, lo: -14, hi: 140, p0: 54, gap: 12, di: 5 }); if (bp !== null) { x = M.round(bp); var bc = A('#3c5488'); ring(x - 6, 47, 4, bc, wO); ring(x + 6, 47, 4, bc, wO); line(x - 6, 47, x - 2, 41, bc, wO); line(x - 2, 41, x + 4, 41, bc, wO); line(x + 6, 47, x + 3, 39, bc, wO); poly([[x - 4, 40], [x - 1, 31], [x + 3, 32], [x + 1, 41]], A('#f0a040'), wO); line(x + 1, 34, x + 4, 39, A('#f0a040'), wO); var bxx9 = bp, sp9 = bxx9 / 4, pd9 = bxx9 / 5.5; for (i = -1; i < 2; i += 2) for (j = 0; j < 2; j++) line(x + i * 6 - M.cos(sp9 + j * 1.57) * 2.6, 47 - M.sin(sp9 + j * 1.57) * 2.6, x + i * 6 + M.cos(sp9 + j * 1.57) * 2.6, 47 + M.sin(sp9 + j * 1.57) * 2.6, mix(bc, '#ffffff', 0.4), wO * 0.8); for (j = 0; j < 2; j++) { var fx9 = x + M.cos(pd9 + (1 - j) * PI) * 2.4, fy9 = 46 + M.sin(pd9 + (1 - j) * PI) * 2.4, kn9 = (fx9 + x - 2) / 2 + 2.6, ky9 = (fy9 + 40) / 2 - 1; limb(x - 2, 40, kn9, ky9, j ? A('#6c5a98') : A('#483c6c'), wO); limb(kn9, ky9, fx9, fy9, j ? A('#6c5a98') : A('#483c6c'), wO); } rect(x - 1, 27, 3, 4, A('#ffd0b0'), wO); rect(x - 2, 26, 5, 2, A('#e05068'), wO); rect(x + 5, 38, 5, 3, A('#d8a868'), wO); }
    }
    /* sunny terrace: parasols, tables, a waiter */
    if (wC > 0.02) {
      var seat = function (X2, col, hair, d, ph, q) { if (q.out) return; if (q.h > 0) { d = q.d; var ls7 = M.round(M.sin((X2 + q.x) * 0.55) * 2), l7 = M.round(3 * q.h); rect(X2 + q.x - 2 + ls7, 51 - l7, 2, l7, A('#4c4a7c')); rect(X2 + q.x + 1 - ls7, 51 - l7, 2, l7, A('#5c5488')); } xf(q.x, -3 * q.h, null, function () { var li2 = (q.h ? 0 : smooth01(M.sin(t * 0.55 + ph), 0.1, 0.55)), nod = !q.h && M.sin(t * 1.3 + ph) > 0.6 ? 1 : 0; vl(X2 - d * 4, 37, 14, T('#5c8ca0'), wC); rect(X2 - 2, 38, 5, 13, A(col), wC); rect(X2 - 3, 39, 7, 12, A(col), wC); rect(X2 - (d > 0 ? 4 : -4), 42, 1, 9, scl(A(col), 0.8), wC); vl(X2 + d * 2, 41, 8, scl(A(col), 0.82), wC); rect(X2 - 2, 32 + nod, 5, 6, A('#ffcfa8'), wC); rect(X2 - 3, 31 + nod, 7, 2, A(hair), wC); vl(X2 - d * 3, 32 + nod, 4, A(hair), wC); var lx2 = X2 + d * lerp(6, 5, li2), ly2 = lerp(42, 37, li2); line(X2 + d * 2, 41, lx2, ly2, A(col), wC); rect(M.round(lx2) - 1, M.round(ly2) - 3, 2, 3, A('#fff4e0'), wC); }); };
      var tabl = function (X2, g) { hl(X2 - 7, 44, 15, A('#fff8ee'), wC); hl(X2 - 6, 45, 13, T('#c8b8b8'), wC); vl(X2, 46, 5, T('#5c6488'), wC); rect(X2 - 4, 41, 2, 3, A(g), wC); rect(X2 + 3, 42, 3, 2, A('#ffffff'), wC); if (cd1 > 0.02) { LI.push([X2 + (X2 < 60 ? H1.x : H2.x), 38, 17, 15, cd1 * 1.5]); rect(X2, 40, 2, 4, '#fff4d8', smooth01(cd1, 0, 0.2)); rect(X2, 38, 2, 2, '#ffc850', smooth01(cd1, 0.2, 0.5)); halo(X2, 39, 7, '#ffa040', cd1 * 0.4); } };
      /* waiter: strolls between the tables; runs for the nearest edge when the day is called off */ on1 = ON('C0 C1');
      var wt9 = st.wt || (st.wt = on1 ? { x: 48, u: 0, lk: 1, s: 1 } : { x: -14, u: 0.04, s: 1 }), tx9; if (on1 && wt9.x === -14 && snw && st.age > 2.8) { wt9.x = 142; wt9.u = 0.52; wt9.s = -1; } if (on1 && !(wt9.x === -14 && st.age < 6)) { if (wt9.lk) wt9.u = (wt9.u + k.dt / 24) % 1; tx9 = wt9.u < 0.5 ? lerp(48, 112, smooth01(wt9.u, 0.04, 0.4)) : lerp(112, 48, smooth01(wt9.u, 0.54, 0.9)); } else { wt9.lk = 0; if (!on1) wt9.e = wt9.e || (wt9.x < 64 ? -14 : 142); tx9 = on1 ? -14 : wt9.e; } if (on1) wt9.e = 0;
      var wd = wt9.lk ? (wt9.u < 0.47 || wt9.u > 0.97 ? 1 : -1) : tx9 > wt9.x ? 1 : tx9 < wt9.x ? -1 : 1; if (wt9.lk) wt9.x = tx9; else if (M.abs(tx9 - wt9.x) < 24 * k.dt) { wt9.x = tx9; if (on1) wt9.lk = 1; else { wt9.x = -14; wt9.e = -14; wt9.u = 0.04; } } else if (wt9.s * wd > -0.2) wt9.x += wd * 24 * k.dt; wt9.s = clamp(wt9.s + wd * k.dt * (wt9.lk ? 2 : 5), -1, 1);
      if (wt9.x > -14) { var wx2 = wt9.x, trx = M.round(wx2) + M.round(wt9.s * 5); person(wx2, 50, 24, A('#fbf6ee'), A('#5a3c4c'), (wx2 - 48) * PI * 10 / 64, wC, 0, wd); rect(M.round(wx2) - 3, 39, 7, 6, A('#4c4a7c'), wC); hl(trx - 3, 31, 7, A('#e8c060'), wC); rect(trx - 1, 28, 2, 3, A('#ff8a70'), wC); rect(trx + 2, 28, 1, 3, A('#a0e0e8'), wC); }
      var par = function (X2, y2, hw, h, c1, c2) { var sy = M.sin(t * (0.8 + k.wf * 3) + X2) * (0.7 + k.wf * 2), j2, x2, h1 = A(c1), h2 = A(c2); rect(X2, y2 + h, 2, 51 - y2 - h, T('#f0e0c8'), wC); rect(X2, y2 - 2, 2, 2, T('#f0e0c8'), wC); for (j2 = 0; j2 < h; j2++) { var w = hw * (0.16 + 0.84 * (j2 + 1) / h); for (x2 = -M.floor(w); x2 <= w; x2++) { var q = M.floor((x2 / w + 1) * 3.5); px(X2 + x2 + 1, y2 + j2, q % 2 ? h1 : h2, wC); } } var d1 = scl(A(c1), 0.82), d2 = scl(A(c2), 0.82); for (x2 = -hw; x2 <= hw; x2++) vl(X2 + x2 + 1, y2 + h, 2 + (M.sin(x2 * 0.9 + sy * 2) > 0.2 ? 1 : 0), M.floor((x2 / hw + 1) * 3.5) % 2 ? d1 : d2, wC); };
      var onT = page === 'C', onP = pgt === 'C0', H3, H4, cd1 = lv('cd', pgt === 'C1' ? 1 : 0, 0.25); H1 = haul('tb1', onT, { out: -52, di: 2, de: 0.5, rdy: !(st.o1 > 0) && (!AC.ch1 || AC.ch1.x < -20) }); H2 = haul('tb2', onT, { out: 48, di: 1, de: 0.8, rdy: !(st.o2 > 0) && (!AC.ch2 || AC.ch2.x > 20) }); st.o1 = clamp((st.o1 === undefined ? (onP ? 1 : 0) : st.o1) + (onP && H1.x === 0 && !H1.l ? k.dt : -k.dt) / 1.2, 0, 1); st.o2 = clamp((st.o2 === undefined ? (onP ? 1 : 0) : st.o2) + (onP && H2.x === 0 && !H2.l ? k.dt : -k.dt) / 1.2, 0, 1); var op1 = smooth01(st.o1, 0, 1), op2 = smooth01(st.o2, 0, 1);
      seat(19, '#5c9cd0', '#6c4440', 1, 0, act('s19', on1 && !H1.out && H1.x > -20, { out: -34, d: 1, di: 0.8 })); seat(41, '#f07c8c', '#e8b050', -1, 2.4, act('s41', on1 && !H1.out && H1.x > -20, { out: -56, d: -1, di: 1.6, v: 29 })); porter(H1, 22, 1, 0); if (!H1.out) xf(H1.x, -2 * H1.l, null, function () { tabl(30, '#ff9a50'); par(29, 19, M.round(lerp(3, 20, op1)), M.round(lerp(17, 7, op1)), '#f0584c', '#fff4e4'); });
      seat(110, '#7c68b8', '#4c3848', -1, 4, act('s110', on1 && !H2.out && H2.x < 20, { out: 32, d: -1, di: 0.8 })); porter(H2, 111, -1, 1); if (!H2.out) xf(H2.x, -2 * H2.l, null, function () { tabl(99, '#80c868'); par(103, 21, M.round(lerp(3, 17, op2)), M.round(lerp(16, 6, op2)), '#ffc040', '#fff6e0'); });
      /* closing time: the chairs go up on the tables */
      H3 = haul('ch1', pgt === 'C2', { out: -52, di: 6, de: 0.3 }); H4 = haul('ch2', pgt === 'C2', { out: 48, di: 4.5, de: 0.3 }); [[H3, 30, 22, 1, 0], [H4, 99, 111, -1, 1]].forEach(function (q) { porter(q[0], q[2], q[3], q[4]); if (!q[0].out) xf(q[0].x, -2 * q[0].l, null, function () { [-6, 2].forEach(function (d) { var X = q[1] + d; rect(X, 42, 5, 2, A('#c87848')); hl(X, 42, 5, A('#e8a468')); vl(X, 36, 6, A('#b06840')); vl(X + 4, 36, 6, A('#b06840')); hl(X, 39, 5, A('#8c5038')); }); }); });
      wC = lC;
      if (cd1 > 0.02) for (i = 0; i < 13; i++) { a = clamp(cd1 * 14 - i, 0, 1); if (a <= 0) continue; x = 9 + i * 9; y = 17 + M.sin(((i * 9) % 54) / 54 * PI) * 3; rect(x, y, 2, 2, '#ffe8a0', a); halo(x, M.round(y), 4, '#ffb050', a * 0.4); }
    }
    /* rain: a crowd of umbrellas, and the whole street upside down in the wet */
    {
      if (nR > 0) { var hw4 = z.wet; z.wet = 1; k.wet = nR; rect(4, 40, 120, 12, mix(T('#34507c'), '#1c2c5c', 0.3), nR * 0.55); wetMir(k, 41, 11, 0.72, 4, 124); z.wet = hw4; }
      if (nR > 0) for (i = 0; i < 5; i++) { x = [47, 107, 74, 90, 30][i]; for (y = 42; y < 51; y++) hl(x - 1 + M.round(M.sin(y * 1.3 + t * 2.1 + i) * 1.1), y, i === 2 ? 5 : 4, i === 2 ? '#ff8a60' : '#ffd070', nR * 0.75 * (1 - (y - 42) / 16)); }
      var UM = [[0, '#ff5a5a', 7, 23], [34, '#ffc840', -5.6, 22], [62, '#40c8b8', 6.2, 24], [91, '#ff80b0', -7.4, 21], [118, '#6c9cff', 5.2, 23], [149, '#ff9a48', -6.4, 24]];
      for (i = 0; i < 6; i++) { var um = UM[i], uu = run('um' + i, ON(i === 1 || i === 4 ? 'R0' : 'R0 R1'), { v: um[2], lo: -22, hi: 150, p0: um[2] > 0 ? um[0] - 22 : 150 - um[0], di: 1.8 + i * 0.9 }); if (uu === null) continue; person(uu, 52, um[3] - 2, A(['#5c78c8', '#b8609c', '#4898a0'][i % 3]), A('#8c5c60'), uu * 0.5, wR, 0, um[2]); var bob = M.sin(uu * 0.9) > 0 ? 1 : 0; vl(M.round(uu) + (um[2] > 0 ? 3 : -3), 31 + bob, 9, A('#fff0d8'), wR); brolly(uu + (um[2] > 0 ? 2 : -2), 24 + bob - (i % 2), 11, A(um[1]), wR); }
      if (!W3.strip) rings({ ra: pR, t: t, stm: 0 }, 56, 104, 45, 50, 5, 0.7);
    }
    /* storm: one figure against the wind, umbrella blown inside out, paper flying */
    var sP = pass('gale', ON('S0 S1'), { a: -40, b: 122, v: 25, di: 1.5 }); if (!sP.out || pS > 0 || nS > 0) {
      if (!sP.out) { var gxf = 19 + M.sin(t * 0.35) * 5 + sP.x, gx2 = M.round(gxf), gu2 = M.sin(t * 2.3), fc2 = A('#e8a83c'), sg = M.sin(gxf * 1.5) * 3; line(gx2 - 2, 45, gx2 - 5 + sg, 51, A('#4a5490'), wS); line(gx2 - 1, 45, gx2 - 4 + sg, 51, A('#4a5490'), wS); line(gx2, 45, gx2 + 3 - sg, 51, A('#4a5490'), wS); line(gx2 + 1, 45, gx2 + 4 - sg, 51, A('#4a5490'), wS); poly([[gx2 - 4, 46], [gx2 + 1, 34], [gx2 + 6, 34], [gx2 + 3, 46]], fc2, wS); poly([[gx2 - 3, 45], [gx2 - 9 - gu2, 47], [gx2 - 1, 39]], scl(fc2, 0.8), wS); rect(gx2 + 3, 30, 5, 5, A('#ffcfae'), wS); rect(gx2 + 2, 29, 6, 2, fc2, wS); rect(gx2 + 2, 30, 2, 4, fc2, wS);
      line(gx2 + 5, 38, gx2 + 11, 35, fc2, wS); var ux = gx2 + 11, tx2 = ux - 5 - gu2, ty2 = 24; line(ux, 36, tx2, ty2 + 1, A('#e8e4ff'), wS); for (i = 0; i < 9; i++) { var hh = i / 8, xx = 3 + hh * 7; hl(M.round(tx2 - xx), M.round(ty2 - hh * hh * 7), 3, A('#ff7048'), wS); hl(M.round(tx2 + xx - 2 + gu2), M.round(ty2 - hh * hh * 7), 3, A('#ff7048'), wS); } hl(M.round(tx2 - 3), ty2, 7, A('#ff7048'), wS); hl(M.round(tx2 - 2), ty2 - 1, 5, A('#ffb080'), wS); line(tx2, ty2, tx2 - 8, ty2 - 6, A('#8c3c50'), wS * 0.8); line(tx2, ty2, tx2 + 7 + gu2, ty2 - 6, A('#8c3c50'), wS * 0.8); }
      for (i = 0; i < 5; i++) { var fu = t * (0.24 + i * 0.03) + i * 0.23; if (!lat('sp', i, M.floor(fu), pS)) continue; fu -= M.floor(fu); x = lerp(-6, 132, fu); y = 36 + (i * 7) % 11 - M.sin(fu * 9 + i * 2) * 7; var fl3 = M.sin(t * 5 + i * 2); if (i % 2) { rect(x, y, 4, fl3 > 0 ? 3 : 1, A('#f4f0ff'), wS); } else rect(x, y, 2, fl3 > 0 ? 2 : 1, A('#e89a50'), wS); }
      if (!W3.strip) wetMir({ wet: nS, t: t }, 42, 9, 0.4, 4, 124);
    }
    var g12;
    /* partly: a painter who can never finish, because the light keeps moving */
    g12 = 1; on1 = page === 'P'; var Q1 = act('paint', ON('P0'), { out: -56, d: 1, di: 2, v: 22 }), Q2 = haul('bench', on1, { out: 66, di: 1.6, de: 0.2, rdy: (!AC.lady || AC.lady.x > 12) && (!AC.pain2 || AC.pain2.out || AC.pain2.x > 8) && (!AC.guitar || AC.guitar.x > 8 || AC.guitar.out) }), Q3 = act('lady', ON('P0 P1') && !Q2.out && Q2.x < 14, { out: 68, d: -1, di: 0.9, v: 27 }), Q4 = pass('spot', ON('P0 P1'), { a: -26, b: 122, v: 30, di: 2.5 }); {
      var pl = 1 - shade(40), pt = st.pc || (st.pc = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]), bcI = M.floor((M.sin(t * 0.55) * 0.5 + 0.5) * 13.9), dab = M.sin(t * 3.2) * 2; pt[bcI] += (pl - pt[bcI]) * M.min(1, k.dt * 4); a = 1; if (!Q1.out) xf(Q1.x, -Q1.h, null, function () { var fo = M.round(Q1.h * 5);
      line(39, 37, 35 + fo, 51, T('#a87850'), a); line(50, 37, 54 - fo, 51, T('#a87850'), a); line(45, 23, 45, 26, T('#a87850'), a); rect(36, 25, 18, 14, A('#c89058'), a); hl(35, 39, 20, A('#a87048'), a);
      for (i = 0; i < 14; i++) { var pc9 = pt[i], cc9 = function (s9, h9) { return mix(A(h9), A(s9), pc9); }; vl(38 + i, 27, 10, cc9('#68bcf8', '#7c88b8'), a); y = [30, 30, 30, 31, 31, 28, 28, 31, 29, 29, 29, 29, 31, 31][i]; vl(38 + i, y, 6, i < 3 ? cc9('#ff9c80', '#8c6c98') : i < 5 ? cc9('#c0a8f0', '#6c68a0') : i < 7 ? cc9('#fff0b0', '#8c88b0') : i < 12 ? cc9('#ffd078', '#8878a0') : cc9('#8ce0b0', '#587c9c'), a); vl(38 + i, 35, 2, cc9('#fff0c0', '#646c9c'), a); }
      }); if (!Q1.out) { fig(23 + Q1.x, 51, { h: 25, d: Q1.h ? Q1.d : 1, st: Q1.x * 0.5, co: A('#fff4e4'), lg: A('#4c5c98'), sk: A('#ffcfa8'), ht: 'beret', hc: A('#d83c54'), hr: A('#8c5038'), sd: Q1.h ? 3 : 0, lc: 4, w: 4, ln: Q1.h ? 0 : 1, ar: [Q1.h ? [13, 3] : [15 + bcI * 0.5 - (dab > 0 ? 1 : 0), 4 + dab * 0.8], null] }, a); if (!Q1.h) { x = 38 + bcI - (dab > 0 ? 1 : 0); line(36 + bcI * 0.5, 31 + dab * 0.8, x + 1, 32 + dab * 0.7, A('#7c5040'), a); rect(x + 1, 31 + dab * 0.7, 2, 2, A(pl > 0.5 ? '#ffd040' : '#5c78d0'), a); }
      xf(Q1.x, 0, null, function () {
      hl(17, 40, 6, A('#c89058'), a); hl(16, 41, 6, A('#c89058'), a); px(17, 39, A('#ff5060'), a); px(19, 39, A('#40b0f0'), a); px(21, 39, A('#ffd040'), a); }); }
      /* bench: she puts up her little parasol for the sun and takes it down for the shade */
      a = 1; st.po = (st.po === undefined ? 1 : st.po) + clamp((shade(70) < 0.4 && !Q3.h && !tn ? 1 : 0) - (st.po === undefined ? 1 : st.po), -k.dt * 1.2, k.dt * 1.2); porter(Q2, 82, -1, 1); if (!Q2.out) xf(Q2.x, -Q2.l, null, function () { hl(62, 45, 18, T('#9c6850'), a); hl(62, 40, 18, T('#9c6850'), a); vl(65, 46, 5, T('#5c5478'), a); vl(78, 46, 5, T('#5c5478'), a); });
      if (!Q3.out) { if (Q3.h > 0) { var lh7 = M.round(M.sin(Q3.x * 0.5) * 2.4), l9 = M.round(4 * Q3.h); rect(68 + Q3.x + lh7, 51 - l9, 2, l9, A('#ffcfa8')); rect(70 + Q3.x - lh7, 51 - l9, 2, l9, A('#e8b490')); }
      xf(Q3.x, -4 * Q3.h, Q3.h && Q3.d > 0 ? 69 : null, function () { rect(67, 38, 6, 8, A('#5cb0a0'), a); rect(Q3.h ? 67 : 66, 45, Q3.h ? 7 : 9, 3, A('#5cb0a0'), a); if (!Q3.h) limb(66, 47, 66, 51, A('#ffcfa8'), a); rect(67, 32, 5, 6, A('#ffd4b4'), a); rect(67, 30, 5, 3, A('#4c3448'), a); rect(71, 30, 2, 7, A('#4c3448'), a); px(68, 34, '#30284c', a); if (Q3.h && !Q3.d) px(70, 34, '#30284c', a); }); xf(Q3.x, -4 * Q3.h, null, function () { line(68, 40, 63, 38, A('#7cccb8'), a); y = 25; vl(63, y, 14, A('#e8d0a8'), a); if (st.po > 0.25) brolly(63, y - 2, M.round(2 + 8 * st.po), A('#c88ce8'), a); else { rect(62, y - 3, 3, 9, A('#c88ce8'), a); px(63, y - 5, A('#8c5cb0'), a); } }); }
      /* spotted dog: up when the sun comes, chin down in the shade */
      a = 1; var du9 = ez(st, 'du', (shade(12) < 0.5 && !tn) || Q4.h ? 1 : 0, k.dt, 5), wg = M.round(M.sin(t * 3) * du9); if (!Q4.out) xf(Q4.x, -4 * Q4.h, null, function () { if (Q4.h > 0) for (i = 0; i < 4; i++) rect([7, 9, 14, 16][i] + M.round(M.sin(Q4.x * 0.5 + (i % 2) * PI) * 1.6), 50, 2, 1 + 4 * Q4.h, A(i % 2 ? '#fff4ea' : '#d8ccd4')); rect(6, 47, 13, 4, A('#fff4ea'), a); hl(7, 46, 11, A('#fff4ea'), a); rect(9, 46, 3, 3, A('#54446c'), a); rect(14, 48, 2, 2, A('#54446c'), a); y = M.round(lerp(46, 41, du9)); rect(16, y, 6, 5, A('#fff4ea'), a); rect(20, y + 2, 4, 3, A('#fff4ea'), a); rect(16, y, 2, 4, A('#54446c'), a); px(23, y + 2, '#30284c', a); px(20, y + 1, '#30284c', a); if (y < 45) rect(16, y + 4, 4, 48 - y - 4, A('#fff4ea'), a); line(6, 47, 3, 45 + wg, A('#fff4ea'), a); });
    }
    /* fog: a man in a long coat waits under the lamp, then is gone; one bicycle light grows out of nothing */
    on1 = ON('F0 F2'); {
      var bx9 = run('cyF', ON('F0 F1'), { v: -11.57, lo: -18, hi: 144, p0: 109, gap: 8, di: 2 }); if (bx9 !== null) { /* somebody cycling home, right across, lamp first */ var dkc = mix(T('#545880'), FC, 0.2); cyclist(bx9, 48, -1, [dkc, mix(A('#5c8078'), FC, 0.25), mix(T('#444468'), FC, 0.2), mix(T('#5c5c88'), FC, 0.2), mix(A('#e8bc9c'), FC, 0.15)], g12); x = M.round(bx9); rect(x - 4, 19, 6, 2, mix(A('#b8505c'), FC, 0.2), g12); hl(x - 5, 21, 3, mix(A('#b8505c'), FC, 0.2), g12); for (i = 1; i < 20; i++) vl(x - 8 - i, M.round(36 + i * 0.12 - i * 0.2), M.round(1 + i * 0.4), '#ffe8b0', g12 * 0.4 * (1 - i / 20)); glw(x - 7, 36, 11, 0.3 + 0.6 * lF); rect(x - 8, 35, 2, 3, '#fffbe0', g12); }
      var cm = st.cm || (st.cm = { x: on1 ? 22 : -12, w: 0 }); if (on1) { if (cm.x <= -12) { cm.w = snw ? 1.4 : cm.w + k.dt; if (cm.w > (st.age < 14 ? 2.6 : 5)) { cm.x = -11.9; cm.w = 0; } } else if (cm.x < 41) { cm.x = M.min(41, cm.x + k.dt * (st.age < 14 ? 16 : 6.4)); cm.w = 0; } else if (cm.x === 41 && cm.w < 8) cm.w += k.dt; else if (cm.x === 41 && pgt === 'F2') cm.w = 0; else { cm.x += k.dt * 6.1; if (cm.x > 88 && lF > 0.8) { cm.x = -12; cm.w = 0; } } } else if (cm.x > -12) { cm.x += k.dt * (cm.x < 41 ? 26 : 22); cm.w = 0; if (cm.x > 142 || (cm.x > 83 && lF > 0.9)) cm.x = -12; } else cm.w = 0;
      var dx9 = cm.x, dv = cm.x <= -12 ? 0 : lerp(1, dx9 < 41 ? smooth01(dx9, 4, 34) : 1 - smooth01(dx9, 52, 84), smooth01(lF, 0.1, 0.9)), wat = cm.x === 41 ? smooth01(cm.w, 2.6, 3.2) * (1 - smooth01(cm.w, 5.6, 6.2)) : 0; if (dv > 0.02) { var cq = mix(A('#a87c54'), FC, 0.5 * (1 - dv)); fig(dx9, 51, { h: 26, d: 1, co: cq, lg: T('#4c4c74'), sk: A('#f0c4a4'), ht: 'brim', hc: mix(A('#5c4858'), FC, 0.4 * (1 - dv)), st: (dx9 - 41) * 0.42, sd: 3, lc: 5, w: 4, ar: [[lerp(3, 5, wat), lerp(7, 2, wat)], null] }, dv); x = M.round(dx9); hl(x - 3, 32, 7, scl(cq, 0.75), dv); hl(x - 4, 39, 9, scl(cq, 0.7), dv); if (wat > 0.6) rect(x + 6, 33, 2, 2, '#ffe490', dv); { hl(x + 3, 30, 3, A('#6c4438'), dv); var em = 0.5 + 0.5 * M.sin(t * 1.4); rect(x + 5, 29, 2, 2, mix('#c85030', '#ffb040', em), dv); for (i = 0; i < 9; i++) px(x + 6 + M.sin(i * 0.6 - t * 1.2) * 1.4, 27 - i, '#ffffff', dv * 0.4 * (1 - i / 9)); } }
    }
    /* downpour: the gutters shout, the street runs, and three paper boats are racing */
    on1 = ON('D0'); {
      var wy = 47 - gD * 3 * nD; [['#ffffff', '#f05868', 11, 0, 3], ['#ffd860', '#4c88d0', 9.4, 47, 0], ['#f4a8c8', '#48a878', 12.3, 88, 5]].forEach(function (b, n) { var X9 = run('bt' + n, on1, { v: b[2], lo: -14, hi: 144, p0: b[3] - 14, di: 7 + n }); if (X9 === null) return; X9 = M.round(X9); var Y9 = M.round(wy + 1 + n + M.sin(t * 2.4 + n * 2) * 1), aa = 1, sz9 = [6, 5, 7][n]; for (var j9 = 0; j9 < 3; j9++) hl(X9 - sz9 + j9 * 1.6, Y9 + j9, (sz9 - j9 * 1.6) * 2 + 1, scl(A(b[0]), 1 - j9 * 0.1), aa); if (n === 0) { poly([[X9 - 4, Y9], [X9, Y9 - 7], [X9 + 4, Y9]], A('#ffffff'), aa); line(X9, Y9 - 6, X9, Y9, A('#b8c0d8'), aa); rect(X9, Y9 - 9, 4, 2, A(b[1]), aa); } else if (n === 1) { rect(X9 - 1, Y9 - 6, 1, 6, A('#8c5c4c'), aa); poly([[X9, Y9 - 6], [X9 + 5, Y9 - 2], [X9, Y9 - 1]], A(b[1]), aa); } else { poly([[X9 - 5, Y9], [X9 - 1, Y9 - 5], [X9 + 1, Y9]], A(b[0]), aa); poly([[X9, Y9], [X9 + 2, Y9 - 4], [X9 + 5, Y9]], scl(A(b[0]), 0.85), aa); rect(X9 - 1, Y9 - 8, 1, 3, A('#8c5c4c'), aa); rect(X9, Y9 - 8, 3, 2, A(b[1]), aa); } hl(X9 - sz9 - 5, Y9 + 2, 5, '#ffffff', aa * 0.6); });
      /* a boy in yellow leaps every puddle; his sister shouts from the kerb; a clerk runs under his briefcase */
      a = 1; var ju = st.c * 0.62, jf = ju - M.floor(ju), jh = M.sin(M.min(1, jf / 0.6) * PI) * 8, jx = run('boy', on1, { v: 9, lo: -20, hi: 150, p0: 0, di: 3.5 }), ld = jf > 0.6 ? (jf - 0.6) / 0.4 : 1; if (jx !== null) { fig(jx, 50 - jh, { h: 17, lh: 5, d: 1, co: A('#ffc830'), lg: A('#e85048'), sk: A('#ffd4b4'), ht: 'sou', hc: A('#f0a820'), st: jh > 1 ? 1.57 : jx * 0.9, sd: jh > 1 ? 2 + jh / 4 : 2, lc: 2, ar: [[lerp(4, 5, jh / 8), lerp(3, -4, jh / 8)], [lerp(-3, -5, jh / 8), lerp(4, -4, jh / 8)]] }, a); if (ld < 1) for (i = -3; i <= 3; i++) if (i) rect(jx + i * (1.5 + ld * 2.5), 49 - (4 - M.abs(i)) * 2.6 * M.sin(ld * PI), 2, 2, '#ffffff', a * (1 - ld * 0.6) * (0.3 + 0.7 * nD)); }
      var Q5 = act('sis', on1, { out: -30, d: 1, di: 2.4, sf: 1 }), ch = Q5.h ? 0 : M.max(0, M.sin(st.c * 3.6)) * 2.4, cu9 = (1 - Q5.h) * smooth01(M.sin(st.c * 3.6), -0.5, 0.6); if (!Q5.out) fig(17 + Q5.x, 50 - ch, { h: 20, lh: 5, d: Q5.h ? Q5.d : 1, st: Q5.x * 0.6, co: A('#5cc0c8'), lg: A('#8c5cb0'), sk: A('#f0bc94'), ht: 'hood', hc: A('#48a8b0'), sd: Q5.h ? 2.4 : 0, lc: 4, w: 4, ar: [[Q5.h ? Q5.d * 3 : lerp(5, 6, cu9), lerp(Q5.h ? 5 : 1, -5, cu9)], [lerp(-3, -5, cu9), lerp(5, -5, cu9)]] }, a);
      var cx9 = run('clerk', ON('D0 D1'), { v: -15, lo: -20, hi: 150, p0: 80, gap: 4, di: 1.6 }); if (cx9 !== null) { fig(cx9, 50, { h: 25, d: -1, co: A('#6c70a8'), lg: A('#4c4c7c'), sk: A('#ffcfb0'), hr: A('#a8a0a8'), st: cx9 * 0.5, sd: 5, ln: -2, ar: [[-2, -9], [1, -9]] }, a); rect(cx9 - 7, 24, 12, 7, A('#a86844'), a); hl(cx9 - 7, 24, 12, A('#d08c5c'), a); rect(cx9 - 2, 23, 3, 1, A('#6c4438'), a); for (i = 0; i < 4; i++) px(cx9 - 8 + i * 4, 22 - ((t * 3 + i * 0.4) % 1) * 3, '#ffffff', pD * 0.9); }
    }
    /* hail: ice marbles ping off everything; the tray becomes a roof, the dog thinks it is a game */
    on1 = ON('H0 H1'); a = 1; {
      [[27, '#ff8c70'], [73, '#68b0e8']].forEach(function (q, n) { var hh = haul('ht' + n, on1, { out: n ? 66 : -46, v: 32, di: 1.5 + n * 0.7, de: 0.3 + n * 0.4 }); porter(hh, q[0] + (n ? 10 : -10), n ? -1 : 1, n ? 0 : 1); if (!hh.out) xf(hh.x, -2 * hh.l, null, function () { hl(q[0] - 8, 42, 17, A('#ffffff'), a); rect(q[0] - 8, 43, 17, 3, A(q[1]), a); for (i = 0; i < 4; i++) rect(q[0] - 7 + i * 4, 46, 2, 1, A(q[1]), a); vl(q[0], 46, 5, T('#5c6488'), a); hl(q[0] - 3, 51, 7, T('#5c6488'), a); if (gH > 0.1) { hl(q[0] - 6 + n * 2, 41, 4 + gH * 5, '#ffffff', a); hl(q[0] - 4 + n * 2, 40, gH * 5, '#e8f4ff', a * (gH > 0.4 ? 1 : 0)); } if (!n) { rect(q[0] + 4, 38, 3, 4, A('#e8c060'), a); vl(q[0] + 5, 35, 3, A('#58a868'), a); rect(q[0] + 4, 33, 3, 3, A('#ff6080'), a); } }); });
      var wu9 = run('hw', ON('H0'), { v: 15.8, lo: -16, hi: 142, p0: -16, gap: 9, di: 5 }); if (wu9 !== null) { x = M.round(wu9); fig(x, 51, { h: 25, d: 1, co: A('#ffffff'), lg: A('#3c3c68'), sk: A('#e8b48c'), hr: A('#3c2c40'), st: x * 0.45, sd: 5, ln: 2, ar: [[2, -9], [-2, -9]] }, a); rect(x - 1, 35, 6, 1, A('#3c3c68'), a); rect(x - 3, 40, 7, 6, A('#3c3c68'), a); hl(x - 8, 22, 21, A('#c8d4e8'), a); hl(x - 7, 23, 19, A('#8c9cc0'), a); for (i = 0; i < 3; i++) { var tb9 = t * 1.5 + i * 0.36; if (!lat('tb', i, M.floor(tb9), pH)) continue; tb9 -= M.floor(tb9); rect(x - 6 + i * 7 + tb9 * 4, 21 - M.sin(tb9 * PI) * (6 + i * 2), 2, 2, '#ffffff', a); } }
      if (st.sj === undefined) st.sj = on1 ? 0 : 0.5; var Q6 = pass('hdog', on1, { a: -64, b: 88, v: 29, di: 2.5, rdy: st.sj >= 0.4 && st.sj < 0.9 }); if (Q6.h) st.sj = 0.5; else if (on1 || st.sj < 0.4 || st.sj > 0.9) st.sj = (st.sj + k.dt / 3.4) % 1; var sj = st.sj, sh9 = sj < 0.3 ? M.sin(sj / 0.3 * PI) * 11 : 0, cr9 = sj > 0.9 ? smooth01(sj, 0.9, 0.95) : sj >= 0.3 ? 1 - smooth01(sj, 0.33, 0.4) : 0, cq9 = M.round(cr9 * 2), sy9 = M.round(48 - sh9), sx9 = 50, dg = A('#544868'), dg2 = A('#fff4ea'), op9 = sh9 > 2, hl7 = Q6.h ? M.round(M.sin(Q6.x * 0.55) * 2) : 0; if (!Q6.out) xf(Q6.x, 0, null, function () { if (op9) { poly([[sx9 - 4, sy9 + 3], [sx9 - 2, sy9 - 2], [sx9 + 5, sy9 - 6], [sx9 + 6, sy9 - 1]], dg, a); rect(sx9 + 3, sy9 - 10, 5, 5, dg, a); line(sx9 + 7, sy9 - 9, sx9 + 10, sy9 - 11, dg2, a); line(sx9 + 7, sy9 - 6, sx9 + 10, sy9 - 6, dg2, a); px(sx9 + 6, sy9 - 9, '#ffffff', a); rect(sx9 + 2, sy9 - 11, 2, 4, scl(dg, 0.7), a); line(sx9 - 3, sy9 + 3, sx9 - 6, sy9 + 6, dg, a); line(sx9 - 1, sy9 + 3, sx9 - 3, sy9 + 6, dg, a); line(sx9 + 5, sy9, sx9 + 8, sy9 + 2, dg2, a); if (sj > 0.13) rect(sx9 + 8, sy9 - 8, 2, 2, '#ffffff', a); else rect(sx9 + 9, lerp(6, 28, sj / 0.13), 2, 2, '#ffffff', a); }
      else { rect(sx9 - 5, 44 + cq9, 10, 4, dg, a); rect(sx9 - 5 + hl7, 48 + cq9, 2, 3 - cq9, dg, a); rect(sx9 + 3 - hl7, 48 + cq9, 2, 3 - cq9, dg, a); if (Q6.h) { rect(sx9 - 4 - hl7, 48, 2, 3, scl(dg, 0.75)); rect(sx9 + 2 + hl7, 48, 2, 3, scl(dg, 0.75)); } rect(sx9 - 4, 47 + cq9, 8, 1, dg2, a); rect(sx9 + 3, 39 + cq9, 6, 5, dg, a); rect(sx9 + 8, 41 + cq9, 3, 3, dg2, a); px(sx9 + 7, 40 + cq9, '#ffffff', a); px(sx9 + 10, 41 + cq9, '#30284c', a); rect(sx9 + 3, 37 + cq9, 2, 3, scl(dg, 0.7), a); if (sj > 0.29 && sj < 0.5) rect(sx9 + 10, 42 + cq9, 2, 2, '#ffffff', a); line(sx9 - 5, 44 + cq9, sx9 - 8, 41 + cq9 + M.sin(t * 7), dg, a); } });
      if (!W3.strip) for (i = 0; i < 30; i++) { var hp9 = 1.5 + hsh(i) * 0.7, hu9 = t / hp9 + hsh(i * 5.3), hn9 = M.floor(hu9), hv = hu9 - hn9; if (!lat('hl', i, hn9, pH)) continue; var X0 = 6 + hsh(i * 3.7 + hn9 * 1.9) * 112, dr9 = (hsh(i + hn9 * 2.3) - 0.4) * 14, G0 = X0 > 26 && X0 < 49 && i % 2 ? 25 : (M.abs(X0 - 27) < 8 || M.abs(X0 - 73) < 8) && i % 3 ? 40 : 46 + hsh(i * 9) * 4, hyy, hxx = X0; if (hv < 0.28) hyy = lerp(1, G0, hv / 0.28); else { var b1 = (hv - 0.28) / 0.72, bh9 = b1 < 0.5 ? M.sin(b1 * 2 * PI) * 9 : b1 < 0.8 ? M.sin((b1 - 0.5) / 0.3 * PI) * 3.5 : 0; hyy = G0 - bh9 + (G0 < 41 ? b1 * b1 * (48 - G0) : 0); hxx = X0 + dr9 * b1; } rect(hxx, hyy, 2, 2, '#ffffff', g12 * (hv > 0.9 ? (1 - hv) * 10 : 1)); px(hxx + 1, hyy + 1, '#a8c0e8', g12); }
      for (i = 0; i < 46 * gH; i++) { x = 6 + hsh(i * 2.7) * 114; y = 45 + hsh(i * 8.1) * 6; rect(x, y, 2, 2, '#ffffff', g12); px(x + 1, y + 1, '#a8c0e8', g12); }
      for (x = 26; x < 50; x++) { var hp2 = M.round(gH * (1.6 + M.sin(x * 0.8))); if (hp2 > 0) vl(x, 26 - hp2, hp2, '#ffffff', g12); }
    }
    /* sleet: yesterday's snowman has slumped; one man loses his footing and somebody has him */
    on1 = page === 'E'; a = 1; {
      /* what is left of a snowman arrives and leaves on a sledge */ var Q7 = haul('slump', on1, { out: -66, v: 27, di: 1.8, de: 0.4 }); if (Q7.q !== Q7.x || !Q7.out) { x = M.round(50 + Q7.q); hl(x, 46, 17, A('#b8743c')); px(x + 17, 45, A('#b8743c')); hl(x - 6, 43, 6, A('#e8d0a0')); px(x, 45, A('#b8743c')); }
      if (!Q7.out) xf(Q7.x, M.round(-Q7.l) + 1 - 1, null, function () { rect(51, 41, 12, 3, T('#d4d8e6'), a); rect(53, 38, 8, 3, T('#e4e8f4'), a); rect(55, 34, 6, 5, T('#eef0fa'), a); hl(53, 43, 11, T('#a8aec4'), a); px(59, 36, '#30284c', a); hl(60, 37, 3, A('#f08838'), a); hl(53, 34, 9, A('#4c5c9c'), a); rect(54, 31, 5, 3, A('#4c5c9c'), a); line(53, 40, 49, 43, T('#8c6058'), a); }); porter(Q7, 42, 1, 3);
      if (st.su === undefined) { st.su = ON('E0') ? 2 : -1; st.sr = 0; } var on2 = ON('E0'); if (on2) { if (st.su < 0) { if (st.age > 2.2 && !snw) st.su = 0; } else if (st.sr) { st.su += k.dt * 2.6; } else st.su = (st.su + k.dt) % 21; } else if (st.su >= 0) { if (st.su < 5) { st.sr = lerp(-12, 38, st.su / 5) - 41; st.su = 11; } st.su += k.dt * (st.su < 11 ? 2.4 : 2.7); }
      if (st.su > 11 && st.su !== null && lerp(41, 146, (st.su - 11) / 9.5) + st.sr > 146) { st.su = on2 && !st.sr ? 20.99 : -1; st.sr = 0; }
      var su9 = st.su, mx9 = su9 < 5 ? lerp(-12, 38, su9 / 5) : su9 < 11 ? 38 + smooth01(su9, 5, 5.7) * 3 : lerp(41, 146, (su9 - 11) / 9.5) + st.sr, sl9 = smooth01(su9, 5, 5.6) * (1 - smooth01(su9, 7.6, 8.6)), wx9 = su9 < 5 ? mx9 - 14 : su9 < 6 ? lerp(24, 31, smooth01(su9, 5, 5.7)) : su9 < 11 ? 31 - smooth01(su9, 8.4, 9.4) * 4 : mx9 - 14, fl9 = M.sin(st.c * 6) * sl9, tip9 = smooth01(su9, 9, 9.4) * (1 - smooth01(su9, 10.2, 10.6)), wp9 = su9 < 5 ? (wx9 - 24) * 0.45 : su9 < 8 ? (wx9 - 24) * PI / 7 : su9 < 11 ? (wx9 - 27) * PI / 4 : (wx9 - 27) * 0.45, mp9 = su9 < 5 ? (mx9 - 38) * 0.42 : su9 > 11 ? (mx9 - 41) * 0.42 : 0; if (su9 >= 0) {
      fig(wx9, 51, { h: 22, d: 1, co: A('#d8586c'), lg: A('#5c4c80'), sk: A('#b87c5c'), ht: 'bun', hc: A('#3c2838'), st: wp9, sd: 3, lc: 4, w: 4, ar: [[lerp(3, 7, sl9), lerp(7, 3, sl9)], [lerp(-3, 7, sl9), 7]] }, a);
      fig(mx9 + sl9 * 2, 51 - sl9, { h: 25 - sl9 * 3, d: 1, co: A('#5c8c74'), lg: A('#6c5c54'), sk: A('#ffcfb0'), ht: tip9 > 0.01 ? 'none' : 'cap', hc: A('#a87848'), hr: tip9 > 0.01 ? A('#d8a058') : null, st: mp9, sd: 3.4, ft: sl9 * 8, ln: -sl9 * 6, lc: 1, ar: [[lerp(lerp(3, 6, sl9), 4, tip9), lerp(lerp(7, -6 + fl9 * 3, sl9), -7, tip9)], [lerp(-2, -5, sl9), lerp(7, -7 - fl9 * 3, sl9)]] }, a); if (tip9 > 0.01) { x = M.round(mx9 + tip9 * 3); y = M.round(25 - tip9 * 3); rect(x - 2, y, 5, 2, A('#a87848'), a); hl(x + 2, y + 2, 3, A('#a87848'), a); } if (sl9 > 0.5) for (i = 0; i < 4; i++) rect(mx9 + 11 + i * 2, 49 - M.sin(((su9 * 1.4 + i * 0.2) % 1) * PI) * 4, 2, 1, T('#d8dcec'), a); }
    }
    /* dry lightning: nobody is going anywhere; the whole street has come out to look */
    on1 = page === 'G'; {
      var sg9, pt9 = st.pt = (st.pt || 0) + ((gfl > 0.06 ? 1 : 0) - (st.pt || 0)) * (1 - M.exp(-k.dt * (gfl > 0.06 ? 7 : 2.5))), S9 = function (h) { return mix(A(h), '#2a2054', gfl * 0.55); };
      /* they stroll in, turn their backs to us and look up; walking, we see their faces */
      var gz = function (id, X, out, di, p) { var q = act(id, ON(id === 'g3' || id === 'g4' ? 'G0 G1' : 'G0'), { out: out, d: 0, di: di, v: 26 }); if (q.out) return q; p.d = q.d || p.d; p.bk = q.d === 0 ? 1 : 0; if (q.h > 0) { p.st = lerp(1.57, 0, q.h) + (X + q.x) * 0.45 * (q.h === 1 ? 1 : 0); p.sd = lerp(p.sd, 3, q.h); p.ar = [[lerp(p.ar[0][0], q.d * 2, q.h), lerp(p.ar[0][1], 7, q.h)], p.ar[1] && q.h < 0.5 ? p.ar[1] : null]; } fig(X + q.x, 51, p, 1); return q; };
      gz('g1', 55, -72, 2.2, { h: 27, d: 1, co: S9('#5c88c8'), lg: S9('#4c4878'), sk: S9('#e8b494'), hr: S9('#8c5038'), sd: 1.6, st: 1.57, lc: 1, w: 4, ar: [[7, 7], [-4, 8]] }); gz('g2', 66, -84, 1.8, { h: 17, lh: 5, d: 1, co: S9('#f0a048'), lg: S9('#5c6cb0'), sk: S9('#ffd0b0'), ht: 'wool', hc: S9('#d85868'), sd: 1, st: 1.57, ar: [[lerp(3, 5, pt9), lerp(4, -6, pt9)], [-3, 0]] });
      var Q8 = gz('g3', 76, 64, 2.6, { h: 20, d: 1, co: S9('#b06c98'), lg: S9('#6c5878'), sk: S9('#f0c8b0'), ht: 'brim', hc: S9('#e8dcc8'), sd: 0.8, st: 1.57, lc: 5, w: 4, ln: 1, ar: [[6, 6], null] }); if (!Q8.out) vl(83 + Q8.x + (Q8.h ? M.sin(Q8.x * 0.45) : 0), 39, 12, S9('#8c6450'), 1);
      gz('g4', 93, 46, 1.5, { h: 24, d: -1, co: S9('#58a090'), lg: S9('#4c5078'), sk: S9('#b88060'), hr: S9('#2c2038'), sd: 2, st: 1.57, lc: 0, ar: [[-3, -4], [4, 6]] });
    }
    /* windy: everything loose is on the move, and everybody holds on to something */
    if (wW > 0.02) {
      var fW = wW, ribbon = function (x0, y0, n, col, th, a2) { for (var q = 0; q < n; q++) { var g2 = clamp(gust(x0 + q), 0, 1.2), v = q / n; rect(M.round(x0 + q * (0.55 + 0.45 * M.min(1, g2))), M.round(y0 + q * (1 - M.min(1, g2)) * 0.8 + M.sin(t * 5.4 - q * 0.62) * 1.9 * v * (0.4 + g2)), 1, th, col, a2); } };
      /* balloon seller, heels dug in */
      on1 = page === 'W'; var Q9 = pass('blns', ON('W0'), { a: -72, b: 112, v: 29, di: 1.6 }), bg = clamp(gust(44 + Q9.x), 0, 1.3), pu2 = M.round(bg * 2), bX = 27 + pu2, bw7 = M.sin(Q9.x * 0.45) * 4; if (!Q9.out) xf(Q9.x, 0, null, function () { var th3 = -1.32 + bg * 0.82 + M.sin(t * 1.9) * 0.06, hx3 = bX + 8, hy3 = 37, bcx = hx3 + 3 + M.cos(th3) * 22, bcy = hy3 - 1 + M.sin(th3) * 13, cl4 = A('#4c68b4');
      var fA = Q9.h ? 27 + bw7 : 31, fB = Q9.h ? 27 - bw7 : 23; line(bX - 1, 44, fA, 51, A('#4c4470'), wW); line(bX, 44, fA + 1, 51, A('#4c4470'), wW); line(bX - 3, 44, fB - 1, 51, A('#5c5488'), wW); line(bX - 2, 44, fB, 51, A('#5c5488'), wW); poly([[bX - 5, 46], [bX - 5 - pu2 * 0.5, 34], [bX + 1 - pu2 * 0.5, 34], [bX + 3, 46]], cl4, wW); rect(bX - 5 - pu2 * 0.5, 28, 5, 6, A('#ffd0ac'), wW); rect(bX - 6 - pu2 * 0.5, 26, 7, 3, A('#c84c5c'), wW); hl(bX - 1 - pu2 * 0.5, 28, 4, A('#c84c5c'), wW); line(bX - 1, 36, hx3, hy3, A('#7c94d8'), wW); line(bX - 1, 37, hx3, hy3 + 1, A('#7c94d8'), wW); rect(hx3 - 1, hy3, 3, 2, A('#ffd0ac'), wW); ribbon(bX + 1, 34, 8, A('#ffc040'), 2, wW);
      for (var ps9 = 0; ps9 < 2; ps9++) [[-6, 2, '#ffcc48'], [9, 3, '#58b8f0'], [-7, -5, '#68cc88'], [1, 2, '#ff5c6c'], [8, -5, '#ffa048'], [0, -7, '#c884e8']].forEach(function (b, n) { var bx3 = M.round(bcx + b[0] + M.sin(t * 2.2 + n * 1.7) * (0.5 + bg)), by3 = M.round(M.max(16, bcy + b[1] + M.sin(t * 1.8 + n * 2.3) * (0.4 + bg * 0.6))), bcA = A(b[2]); if (!ps9) { line(hx3, hy3, bx3, by3 + 4, T('#fff4e4'), wW * 0.75); return; } rect(bx3 - 2, by3 - 4, 5, 9, bcA, wW); rect(bx3 - 3, by3 - 3, 7, 6, bcA, wW); vl(bx3 + 3, by3 - 2, 4, scl(bcA, 0.8), wW); rect(bx3 - 2, by3 - 3, 2, 2, '#ffffff', wW * 0.7); px(bx3, by3 + 5, scl(bcA, 0.8), wW); }); });
      /* a woman and her dog, noses to the wind */
      var wX = run('wdog', ON('W0 W1'), { v: -5.2, lo: -52, hi: 164, p0: 90, di: 2 }); if (wX !== null) { var stp = wX * 0.5, wgl = clamp(gust(wX), 0, 1.2), ln2 = M.round(wgl * 2), cw3 = A('#c85890'), lg3 = M.round(M.sin(stp) * 3); x = M.round(wX); line(x + 1, 44, x + lg3, 51, A('#54487c'), wW); line(x + 2, 44, x + 1 + lg3, 51, A('#54487c'), wW); line(x + 1, 44, x + 2 - lg3, 51, A('#443c6c'), wW); poly([[x - 3 - ln2, 34], [x + 2 - ln2, 34], [x + 5, 46], [x - 3, 46]], cw3, wW); poly([[x + 2, 41], [x + 5, 46], [x + 8 + wgl * 3, 43 - wgl * 2 + M.sin(t * 5.4) * 1.2]], scl(cw3, 0.84), wW); rect(x - 3 - ln2, 28, 5, 6, A('#ffd4b4'), wW); rect(x - 2 - ln2, 26, 5, 3, A('#6c4440'), wW); ribbon(x + 2 - ln2, 28, 7, A('#6c4440'), 2, wW); ribbon(x + 1 - ln2, 33, 15, A('#ffd048'), 2, wW); line(x - 3, 39, x - 9, 41, cw3, wW);
      var dgx = x - 24, dt3 = M.sin(wX * 1.3) > 0, dc3 = A('#d88c54'), de = A('#8c5040'); line(x - 9, 41, dgx + 5, 44, A('#ffe8b0'), wW); rect(dgx, 43, 11, 5, dc3, wW); rect(dgx, 46, 9, 2, A('#fff0dc'), wW); rect(dgx - 5, 39, 7, 5, dc3, wW); rect(dgx - 8, 41, 4, 3, A('#fff0dc'), wW); px(dgx - 8, 41, '#2a2040', wW); px(dgx - 4, 40, '#2a2040', wW); for (i = 0; i < 2; i++) for (j = 0; j < 6; j++) rect(dgx + j, M.round(39 + i * 2 + j * (0.7 - wgl * 0.9) + M.sin(t * 6 - j * 0.6 + i) * j * 0.16), 1, 2, i ? de : scl(de, 1.2), wW); vl(dgx + (dt3 ? 1 : 2), 48, 4, dc3, wW); vl(dgx + (dt3 ? 3 : 1), 48, 4, de, wW); vl(dgx + (dt3 ? 8 : 10), 48, 4, dc3, wW); vl(dgx + (dt3 ? 10 : 8), 48, 4, de, wW); line(dgx + 10, 43, dgx + 14, 41 + M.sin(t * 6), dc3, wW); }
      /* the hat, and the man it belongs to */
      st.hc = (st.hc === undefined ? 5 : st.hc) + k.dt; var mX = run('hat', ON('W0 W1'), { v: 14.26, lo: -24, hi: 140, p0: 47, gap: 3.5, di: 3.5 }); if (mX !== null) { var sp3 = mX * 0.6, mg = M.sin(sp3) * 6, cm3 = A('#4c9c94'), hop3 = M.abs(M.cos(sp3)) * 1.6, by4 = -M.round(hop3), hX = mX + 19 + M.sin(st.hc * 1.7) * 5, hY = 47 - M.abs(M.sin(st.hc * 2.3)) * (7 + 5 * M.sin(st.hc * 0.8)); x = M.round(mX);
        line(x, 43 + by4, x + mg, 51 - M.max(0, mg * 0.4), A('#4c4878'), wW); line(x + 1, 43 + by4, x + 1 + mg, 51 - M.max(0, mg * 0.4), A('#4c4878'), wW); line(x, 43 + by4, x - mg, 51 - M.max(0, -mg * 0.4), A('#5c5890'), wW); line(x + 1, 43 + by4, x + 1 - mg, 51 - M.max(0, -mg * 0.4), A('#5c5890'), wW); poly([[x - 3, 45 + by4], [x + 2, 33 + by4], [x + 7, 34 + by4], [x + 3, 46 + by4]], cm3, wW); poly([[x - 1, 40 + by4], [x - 3, 46 + by4], [x - 6, 41 + by4 + M.sin(t * 5.4) * 1.5]], scl(cm3, 0.82), wW); rect(x + 4, 28 + by4, 5, 6, A('#ffd0ac'), wW); rect(x + 3, 28 + by4, 2, 4, A('#8c5c4c'), wW); ribbon(x + 6, 26 + by4, 4, A('#8c5c4c'), 1, wW); line(x + 5, 36 + by4, x + 13, 38 + by4, cm3, wW); line(x + 5, 37 + by4, x + 13, 39 + by4, cm3, wW); rect(x + 13, 38 + by4, 2, 2, A('#ffd0ac'), wW); ribbon(x + 6, 33 + by4, 11, A('#f05c50'), 2, wW);
        var hr = M.sin(st.hc * 3.1), hc3 = A('#7c5040'), hb3 = A('#ffc860'); if (M.abs(hr) > 0.45) { var hs3 = hr > 0 ? 1 : -1; hl(M.round(hX - 4), M.round(hY), 9, hc3, wW); rect(M.round(hX - 2), M.round(hY) + (hs3 > 0 ? -4 : 1), 5, 4, hc3, wW); hl(M.round(hX - 2), M.round(hY) - hs3, 5, hb3, wW); } else { vl(M.round(hX), M.round(hY - 5), 8, hc3, wW); rect(M.round(hX) + 1, M.round(hY - 3), 4, 5, hc3, wW); vl(M.round(hX) + 1, M.round(hY - 3), 5, hb3, wW); } }
      /* leaves in the gusts, a few loose pages higher up */
      wW = fW; st.lf = (st.lf || 0) + k.dt * (0.6 + 0.4 * gst); for (i = 0; i < 17; i++) { var lu3 = st.lf * (0.2 + 0.1 * hsh(i * 3)) + hsh(i * 7); if (!lat('lf', i, M.floor(lu3), pW)) continue; lu3 -= M.floor(lu3); var lx3 = lu3 * 140 - 8, lg4 = gust(lx3); y = 19 + hsh(i * 11 + 2) * 30 - lg4 * 5 * hsh(i) + M.sin(lu3 * 15 + i) * 3; rect(lx3, y, M.sin(t * 4 + i * 2) > 0 ? 3 : 2, M.sin(t * 5 + i) > 0 ? 2 : 1, A(['#ff9c38', '#e85c38', '#ffc848', '#c86c3c'][i % 4]), wW); }
      for (i = 0; i < 2; i++) { var nu = st.lf * 0.17 + i * 0.5; if (!lat('pg', i, M.floor(nu), pW * (page === 'W' ? 1 : 0.5))) continue; nu -= M.floor(nu); var nx2 = nu * 160 - 16, tn2 = M.sin(t * 3 + i * 2); y = 24 + i * 9 + M.sin(nu * 12 + i) * 6; poly([[nx2, y], [nx2 + 7, y - tn2 * 2], [nx2 + 8, y + 5 - tn2], [nx2 + 1, y + 5 + tn2]], A('#f8f2e4'), wW); hl(nx2 + 2, y + 2, 4, A('#8c88a4'), wW); }
    }
    /* ---- the evening and the night shift. Everybody here has a reason to be out ---- */
    var npc = function (id, hrs, q) {
      var on = ON(hrs), x, d, wlk, s0 = null, p = q.p, w; if (q.v) { x = run(id, on, { v: q.v, lo: -18, hi: 146, p0: q.x, gap: q.gap === undefined ? 4 : q.gap, di: q.di || 2.5 }); if (x === null) return null; d = q.v > 0 ? 1 : -1; wlk = 1; } else { s0 = act(id, on, { out: q.out, d: q.d || 0, di: q.di || 3, v: 24 }); if (s0.out) return null; x = q.x + s0.x; wlk = s0.h; d = s0.h ? s0.d : q.d || 0; if (q.sway && !s0.h) { w = M.sin((st['sw' + id] = (st['sw' + id] || 0) + k.dt) * (q.sr || 0.35)); x += w * q.sway; d = M.cos(st['sw' + id] * (q.sr || 0.35)) > 0 ? 1 : -1; if (M.abs(M.cos(st['sw' + id] * (q.sr || 0.35))) < 0.12) d = 0; wlk = 1; } else if (q.sway) { x += M.sin((st['sw' + id] || 0) * (q.sr || 0.35)) * q.sway; } }
      var f = {}; for (w in p) f[w] = p[w]; f.co = A(p.co); f.lg = A(p.lg); f.sk = A(p.sk); if (p.hc) f.hc = A(p.hc); if (p.hr) f.hr = A(p.hr); f.d = d; f.st = wlk ? x * 0.5 : 1.57; f.sd = wlk ? 3.2 : p.sd || 1; if (wlk && !q.v && !q.sway) f.ar = [[d * 2, 7], null]; else if (q.ar) f.ar = q.ar(d);
      if (q.pre) q.pre(M.round(x), d, wlk); fig(x, q.b || 51, f, 1); if (q.pr) q.pr(M.round(x), d, wlk, s0); return x;
    }, lant = function (x, y, g, r) { rect(x - 1, y, 3, 4, '#ffe090'); hl(x - 1, y - 1, 3, A('#4c4468')); hl(x - 1, y + 4, 3, A('#4c4468')); px(x, y + 1, '#fffbe4'); halo(x, y + 2, 6, '#ffa848', 0.45); LI.push([x, y + 3, r || 19, 15, g || 1.5]); }, broom = function (x, d, sw) { var e = d || 1; line(x + e * 2, 33, x + e * (6 + sw), 49, A('#c89868')); rect(x + e * (6 + sw) - 2, 48, 5, 3, A('#e8c060')); }, sweep = M.sin(t * 2.6) * 2;
    /* clear: the lamplighter; later the waiter sweeps between the tables */
    npc('lgt', 'C1', { v: 9, x: 20, gap: 1e6, di: 2, p: { h: 24, co: '#5c6ca8', lg: '#4c4c74', sk: '#f0c4a0', ht: 'cap', hc: '#3c3860', lc: 3 }, ar: function () { return [[4, -2], [3, 3]]; }, pr: function (x) { line(x + 3, 38, x + 7, 21, A('#c8a070')); rect(x + 6, 18, 2, 3, '#ffc850'); halo(x + 7, 19, 5, '#ffa040', 0.5); LI.push([x + 5, 26, 12, 12, 0.8]); } });
    npc('swpC', 'C2', { x: 73, out: 76, sway: 6, di: 4, p: { h: 24, co: '#fbf6ee', lg: '#3c3c68', sk: '#ffd0b0', hr: '#5a3c4c' }, ar: function (d) { return [[(d || 1) * 4, 4 + sweep * 0.4], [(d || 1) * 3, 7]]; }, pr: function (x, d, w, s) { rect(x - 3, 40, 7, 6, A('#4c4a7c')); broom(x, d, s.h ? 0 : sweep); } });
    /* partly: easel packed, the painter shares the lady's bench; at night somebody plays there */
    var bench1 = function (id, hrs, X, di, col, hair, face, extra) { var q = act(id, ON(hrs) && AC.bench && AC.bench.x === 0, { out: 134 - X, d: -1, di: di, v: 27 }); if (q.out) return; if (q.h > 0) { var u = M.round(M.sin((X + q.x) * 0.5) * 2.4), v = M.round(4 * q.h); rect(X + q.x - 1 + u, 51 - v, 2, v, A('#4c4c78')); rect(X + q.x + 1 - u, 51 - v, 2, v, A('#5c5c88')); } xf(q.x, -4 * q.h, q.h && q.d > 0 ? X + 1 : null, function () { rect(X - 1, 38, 6, 8, A(col)); vl(X + 4, 39, 7, scl(A(col), 0.8)); if (q.h < 0.5) { rect(X - 3, 45, 8, 3, A('#5c5c88')); limb(X - 3, 47, X - 3, 50, A('#4c4c78')); hl(X - 5, 51, 4, A('#3c3050')); } rect(X - 1, 32, 5, 6, A(face)); px(X, 34, '#30284c'); if (q.h && !q.d) px(X + 2, 34, '#30284c'); extra(X, q, hair); }); };
    bench1('pain2', 'P1', 76, 5, '#fff4e4', '#8c5038', '#ffcfa8', function (X, q, h) { rect(X + 2, 31, 2, 4, A(h)); rect(X - 2, 29, 7, 2, A('#d83c54')); hl(X - 1, 28, 5, A('#d83c54')); var g = q.h ? 0 : smooth01(M.sin(t * 0.5), 0.4, 0.7); line(X, 40, X - 4, 43 - g * 6, A('#e8dcc8')); rect(X - 6, 41 - g * 6, 2, 3, A('#ff9a50')); });
    { var Lg = haul('lgu', ON('P2'), { out: 74, di: 6.5, de: 0.2 }); porter(Lg, 60, -1, 2); if (!Lg.out) { lant(M.round(58 + Lg.x), 45 - M.round(Lg.l * 5), 1.8, 24); LI.push([68 + Lg.x, 37, 17, 16, 2.4]); } }
    bench1('guitar', 'P2', 71, 5, '#e8b040', '#6c4030', '#e8b48c', function (X, q, h) { rect(X - 1, 30, 6, 3, A(h)); vl(X + 4, 31, 5, A(h)); vl(X + 3, 36, 2, A(h)); disc(X, 43, 3, A('#d88840')); disc(X + 3, 44, 2, A('#d88840')); px(X, 43, '#4c2c2c'); line(X - 3, 42, X - 11, 37, A('#8c5438')); rect(X - 13, 35, 3, 3, A('#6c4030')); var g = q.h ? 0 : M.round(M.sin(t * 4.2) * 1.2); line(X + 4, 40, X + 1, 42 + g, A('#94609c')); rect(X, 42 + g, 2, 2, A('#c08c64')); rect(X - 8, 38, 2, 2, A('#c08c64')); });
    /* windy: the shop board has to come in; at night one man, collar up */
    npc('board', 'W1', { v: 7, x: 66, gap: 5, di: 4, p: { h: 24, ln: 2, co: '#e8e0d0', lg: '#4c4870', sk: '#e8b48c', hr: '#6c3c34', lc: 3 }, ar: function () { return [[7, 3], [6, 8]]; }, pr: function (x) { var w = M.sin(t * 5) * 1.6; poly([[x + 4, 33], [x + 14, 31 + w], [x + 15, 45 + w], [x + 5, 47]], A('#8c5c40')); poly([[x + 5, 34], [x + 13, 33 + w], [x + 13, 44 + w], [x + 6, 45]], A('#3c5450')); hl(x + 7, 37, 5, A('#fff0d8')); hl(x + 7, 40, 4, A('#ffc860')); } });
    npc('collar', 'W2', { x: 60, out: 96, sway: 17, sr: 0.3, di: 3, p: { h: 24, ln: -2, co: '#5c8cb4', lg: '#4c5478', sk: '#ffd0ac', ht: 'cap', hc: '#a85c4c', lc: 5, w: 4 }, ar: function (d) { return [[(d || 1) * 2, 5], null]; }, pr: function (x) { rect(x - 3, 32, 6, 2, A('#c85850')); for (var n = 0; n < 9; n++) rect(x + 1 + n, 32 + M.sin(t * 5.4 - n * 0.6) * n * 0.18, 1, 2, A('#c85850')); } });
    /* market: when the stalls are gone the sweeper comes, and the empty crates wait for morning */
    var Hc = haul('crates', ON('O2'), { out: -44, di: 6, de: 0.3 }); porter(Hc, 10, 1, 3); if (!Hc.out) xf(Hc.x, -2 * Hc.l, null, function () { [[17, 45], [25, 45], [21, 39]].forEach(function (q) { rect(q[0], q[1], 7, 6, A('#b8804c')); hl(q[0], q[1], 7, A('#e0ac70')); hl(q[0], q[1] + 3, 7, A('#7c4c38')); vl(q[0], q[1], 6, A('#7c4c38')); }); rect(23, 37, 2, 2, A('#ff9a40')); });
    npc('swpO', 'O2', { x: 62, out: 104, sway: 22, sr: 0.17, di: 4, p: { h: 23, co: '#ffc04c', lg: '#6c78a8', sk: '#d8986c', ht: 'cap', hc: '#ffa040', lc: 2, w: 4 }, ar: function (d) { return [[(d || 1) * 4, 4 + sweep * 0.4], [(d || 1) * 3, 7]]; }, pr: function (x, d, w, s) { d = d || 1; broom(x, d, s.h ? 0 : sweep); hl(x - 3, 40, 7, A('#fffbe0')); lant(x - d * 5, 39, 1.4, 20); if (!s.h) for (var n = 0; n < 3; n++) rect(x + d * (11 + n * 3 + sweep) - (d < 0 ? 1 : 0), 49 - (n % 2), 2, 1, A(['#70b860', '#e8e0d0', '#ff9a40'][n])); } });
    /* fog: people find their way home behind their own lanterns */
    [['fl1', 5.2, 96, 24, '#a85c58', 'brim', '#5c4450', '#ffd0b0'], ['fl2', -4.3, 70, 20, '#5c78a0', 'hood', '#4c6488', '#d8a07c'], ['fl3', 6, 8, 22, '#8c8450', 'wool', '#c86048', '#f0c4a0']].forEach(function (q, n) { npc(q[0], 'F1', { v: q[1], x: q[2], di: 2 + n * 1.6, gap: 2, p: { h: q[3], co: mix(q[4], '#9c9894', 0.25), lg: '#4c4c64', sk: q[7], ht: q[5], hc: q[6], lc: 5, w: 4 }, ar: function (d) { return [[d * 7, 2], null]; }, pr: function (x, d) { lant(x + d * 8, 51 - q[3] + 11, 1.2); } }); });
    /* rain: two wait it out in the lit shop doorway; at night one umbrella for two */
    npc('aw1', 'R1', { x: 67, out: -86, d: 1, di: 3, b: 50, p: { h: 24, co: '#5c8c9c', lg: '#4c4c70', sk: '#ffd0b0', hr: '#e0b060', lc: 4, ar: [[3, 6], null] }, ar: function () { return [[3, M.sin(t * 0.7) > 0.5 ? 3 : 6], [-2, 7]]; } }); npc('aw2', 'R1', { x: 77, out: -98, d: -1, di: 2, b: 50, p: { h: 20, co: '#c07848', lg: '#5c4c6c', sk: '#a86c4c', ht: 'bun', hc: '#2c2430', lc: 5, w: 4 }, ar: function () { return [[-3, 4], [-4, 6]]; } });
    npc('two1', 'R2', { x: 68, out: 72, d: 1, di: 3, p: { h: 24, co: '#6c98d8', lg: '#54548c', sk: '#ffc8a0', hr: '#5c3c34', lc: 3 }, ar: function () { return [[4, 0], null]; }, pr: function (x, d, w) { fig(x + 8, 51, { h: 21, d: w ? d : -1, co: A('#d8a848'), lg: A('#5c4870'), sk: A('#ffd4b4'), hr: A('#a84c38'), lo: 5, lc: 5, st: w ? x * 0.5 + 1 : 1.57, sd: w ? 3 : 1, ar: [[-3, 3], null] }, 1); vl(x + 4, 24, 13, A('#fff0d8')); brolly(x + 4, 18 + (M.sin(w ? x : t * 1.1) > 0 ? 1 : 0), 14, A('#e84c60'), 1); } });
    /* downpour: the shopkeeper sweeps the flood from his step; at night the watchman */
    npc('mop', 'D1', { x: 74, out: 80, d: 0, di: 3, sway: 5, b: 50, p: { h: 24, co: '#e0d4c0', lg: '#54648c', sk: '#ffc8a4', hr: '#8c5038' }, ar: function (d) { return [[(d || 1) * 4, 4 + sweep * 0.4], [(d || 1) * 3, 7]]; }, pr: function (x, d, w, s) { rect(x - 3, 39, 7, 6, A('#4c8c7c')); broom(x, d, s.h ? 0 : sweep * 1.6); if (!s.h) for (var n = 0; n < 4; n++) { var u = (t * 1.2 + n * 0.25) % 1; rect(x + (d || 1) * (9 + u * 8), 48 - M.sin(u * PI) * 5, 2, 2, '#dcecff', (1 - u)); } } });
    npc('watch', 'D2 G2 S2', { x: 58, out: 112, sway: 32, sr: 0.2, di: 3, p: { h: 25, co: '#d8b040', lg: '#4c4c6c', sk: '#d8a47c', ht: 'sou', hc: '#c09830', lc: 6, w: 4 }, ar: function (d) { return [[(d || 1) * 7, 2], null]; }, pr: function (x, d) { lant(x + (d || 1) * 8, 37, 2.2, 26); } });
    /* hail: cutlers and a schoolgirl squeeze under the awning; at night the ice is shovelled */
    npc('hs1', 'H1', { x: 32, out: -50, d: 1, di: 4, b: 49, p: { h: 18, lh: 5, co: '#d85870', lg: '#5c5c94', sk: '#ffd4b8', ht: 'beret', hc: '#3c6cb0', lc: 3 }, ar: function () { return [[4, M.sin(t * 0.8) > 0.2 ? 0 : 3], null]; } }); npc('hs2', 'H1', { x: 41, out: -60, d: 1, di: 3, b: 49, p: { h: 24, co: '#4c7c6c', lg: '#4c4870', sk: '#b87c58', ht: 'brim', hc: '#3c3448', lc: 5, w: 4 }, ar: function () { return [[3, 6], [-3, 6]]; } });
    var Lh = haul('lsh', ON('H2'), { out: 76, di: 2.5, de: 0.2 }); porter(Lh, 64, -1, 1); if (!Lh.out) { lant(M.round(65 + Lh.x), 44 - M.round(Lh.l * 5), 1.8, 24); LI.push([74 + Lh.x, 34, 17, 17, 2.4]); }
    npc('shov', 'H2', { x: 72, out: 68, d: 1, di: 6.2, p: { h: 24, co: '#e85c48', lg: '#5c6494', sk: '#ffd4b4', ht: 'wool', hc: '#3c9cc8', lc: 2, w: 4, ln: 1 }, ar: function () { var g = smooth01(M.sin(t * 1.8), -0.4, 0.8); return [[6, 6 - g * 6], [4, 8 - g * 4]]; }, pr: function (x, d, w) { var g = w ? 0 : smooth01(M.sin(t * 1.8), -0.4, 0.8), up = M.cos(t * 1.8) > 0; line(x + 2, 40 - g * 3, x + 11, 49 - g * 10, A('#c89868')); rect(x + 10, 47 - g * 10, 5, 3, A('#a8b4cc')); if (!w && up && g > 0.05) hl(x + 10, 46 - g * 10, 5, '#ffffff'); if (!w) { for (var n = 0; n < 4; n++) hl(x + 17 - 6 + n * 1.5, 51 - n, 13 - n * 3, n ? '#e8f0ff' : '#b8c8e8'); if (!up) for (n = 0; n < 3; n++) rect(x + 15 + (1 - g) * 6 + n * 2, 38 + (1 - g) * 9 - (n % 2) * 2, 2, 2, '#ffffff'); } } });
    /* sleet: grit goes down at dusk; at night a man with a warm loaf waits under the awning */
    npc('grit', 'E1', { x: 66, out: 104, sway: 26, sr: 0.2, di: 3, p: { h: 24, co: '#e89038', lg: '#4c4c68', sk: '#c88c68', ht: 'wool', hc: '#4c6c9c', lc: 2, w: 4 }, ar: function (d) { d = d || 1; return [[d * (6 + M.sin(t * 3) * 2), 3 + M.cos(t * 3)], [-d * 4, 7]]; }, pr: function (x, d, w, s) { d = d || 1; rect(x - (d > 0 ? 7 : -2), 40, 6, 5, A('#7c8ca4')); hl(x - (d > 0 ? 7 : -2), 40, 6, A('#d8c098')); if (!s.h) for (var n = 0; n < 7; n++) { var u = (t * 1.1 + n * 0.143) % 1; px(x + d * (8 + u * 9), 36 + (n % 3) * 2 + u * u * 13, '#e8d4a8'); } } });
    npc('loaf', 'E2', { x: 43, out: 100, d: 1, di: 3, b: 50, p: { h: 24, co: '#4c8c8c', lg: '#4c5078', sk: '#ffd0b0', ht: 'brim', hc: '#4c3c50', lc: 5, w: 4 }, ar: function () { return [[4, 5 - 3 * smooth01(M.sin(t * 0.6), 0.3, 0.7)], null]; }, pr: function (x) { line(x - 5, 41, x + 7, 36, A('#e8a850')); line(x - 5, 42, x + 7, 37, A('#c87c3c')); for (var n = 0; n < 5; n++) px(x + 8 + M.sin(t * 1.5 + n), 34 - n, '#ffffff', 0.4 - n * 0.07); } });
    /* snow: a lantern is set beside the snowman; when the children are in bed the fox comes by */
    var Hl = haul('lnt', ON('N1 N2'), { out: -46, di: 2.5, de: 0.3 }); porter(Hl, 18, 1, 3); if (!Hl.out) lant(M.round(29 + Hl.x), 46 - M.round(Hl.l * 5), 1.8, 26);
    var fx1 = run('fox', ON('N2') && !st.late, { v: 11, lo: -20, hi: 144, p0: 14, gap: 3, di: 5 }); if (fx1 !== null) { var fs1 = M.sin(fx1 * 0.55) * 2, fO = A('#e87838'), fD = A('#8c4430'), fW = A('#fff4ec'); x = M.round(fx1); rect(x - 5 + fs1, 46, 2, 5, fD); rect(x - 3 - fs1, 46, 2, 5, fO); rect(x + 3 + fs1, 46, 2, 5, fD); rect(x + 5 - fs1, 46, 2, 5, fO); rect(x - 5, 43, 12, 4, fO); hl(x - 3, 46, 8, fW); rect(x + 6, 39, 5, 5, fO); rect(x + 11, 42, 3, 2, fW); px(x + 14, 42, '#241c30'); px(x + 9, 40, '#241c30'); rect(x + 6, 37, 2, 2, fD); rect(x + 9, 37, 2, 2, fD); for (i = 0; i < 9; i++) rect(x - 6 - i, 43 + M.sin(i * 0.35) * 2 - (i > 4 ? 0 : 0), 1, i > 6 ? 2 : 3 + (i > 2 && i < 6 ? 1 : 0), i > 6 ? fW : fO); }
    /* storm: the conductor walks his dead tram with a lantern */
    npc('cond', 'S1', { x: 46, out: -64, d: 1, di: 5, p: { h: 24, co: '#4c5c9c', lg: '#3c3c60', sk: '#ffd0ac', ht: 'cap', hc: '#38406c', lc: 4, w: 3 }, ar: function () { return [[6, -2 + M.sin(t * 1.2)], null]; }, pr: function (x, d, w) { lant(x + (w ? d * 5 : 7), w ? 40 : M.round(33 + M.sin(t * 1.2)), 1.7); } });
    /* now the lamps do their work on everything that stands near them */
    if (wd1 < 1) { var ea = 1 - wd1; for (i = 0; i < 2; i++) { a = LJ[i] * ea * (1 - lF) * (1 - 0.25 * wk1); x = [48, 108][i]; pool(x, 27, 19, 24, a * 1.05, 1.1, 0.78, 0.3, 14, 51); pool(x, 49, 24, 7, a * 1.1, 1.1, 0.8, 0.3, 45, 51); } if (st.tx > -70 && st.tx < 128) pool(M.round(st.tx) + 30, 46, 40, 8, ea * lampT * 0.7, 1.1, 0.8, 0.35, 42, 51); }
    for (i = 0; i < LI.length; i++) pool(LI[i][0], LI[i][1], LI[i][2], LI[i][3], LI[i][4] * (wn1 + 0.7 * wk1 + 0.4 * wd1) * (1 - 0.45 * lF), 1.05, 0.72, 0.22, 14, 51);
    if (lP > 0.02) for (i = 0; i < 2; i++) { var c8 = (st.c * 5.5 + i * 88 + 30) % 176 - 30; for (y = 15; y < 52; y++) for (j = 0; j < 3; j++) { var w8 = (22 - i * 5) - j * 3; hl(c8 - w8 + (33 - y) * 0.35, y, w8 * 2, '#38489c', lP * 0.14 * (0.35 + 0.65 * k.d) * (1 - 0.85 * wn1 - 0.6 * wk1)); } }
    if (lF > 0.02) fogs(0.2, 4.4, 30, 52);
    if (lD + pD > 0.01 && !W3.strip) { for (i = 0; i < 44; i++) { var rz = hsh(i * 3.1), rq8 = t * (82 + rz * 30) + hsh(i * 7) * 70; if (!lat('dr', i, M.floor(rq8 / 66), pD)) continue; var ry8 = rq8 % 66 - 10, rx8 = 5 + hsh(i * 11 + M.floor((t * (82 + rz * 30) + hsh(i * 7) * 70) / 66)) * 118; vl(rx8, ry8, 5 + rz * 4, '#e8f2ff', (rz > 0.75 ? 0.6 : 0.26)); } for (i = 0; i < 12; i++) { var cu = t * 1.7 + hsh(i * 2.3), cn8 = M.floor(cu), cf = cu - cn8; if (!lat('dc', i, cn8, pD)) continue; var cx8 = 6 + hsh(i * 5 + cn8 * 1.7) * 114, cy8 = 46 + hsh(i * 9 + cn8) * 5, ch8 = M.sin(M.min(1, cf * 1.6) * PI) * 3; if (cf < 0.62) { px(cx8 - 2, cy8 - ch8, '#ffffff'); px(cx8 + 2, cy8 - ch8, '#ffffff'); px(cx8, cy8 - ch8 * 1.5, '#ffffff'); hl(cx8 - 1, cy8, 3, '#ffffff', 0.8); } } }
    { if (!W3.strip) for (i = 0; i < 22; i++) { var ez8 = hsh(i * 3.7), ev8 = i % 3 ? 44 : 19, eq8 = t * ev8 + hsh(i * 7) * 60; if (!lat('sl', i, M.floor(eq8 / 60), pE)) continue; var ey8 = eq8 % 60 - 6, ex8 = (hsh(i * 11) * 126 + ey8 * 0.3) % 122 + 3; if (i % 3) { px(ex8, ey8, '#dce6f8', 0.6); px(ex8, ey8 + 1, '#dce6f8', 0.7); px(ex8 + 0.5, ey8 + 2, '#dce6f8', 0.7); } else rect(ex8, ey8, 2, 2, '#f4f8ff', 0.85); }
      var id8; if (gE > 0.01) for (x = 18; x < 112; x += 7) { var ln8 = M.round(gE * (3 + hsh(x * 1.3) * 6)); vl(x, 3, ln8, '#e4f2ff', 0.9); vl(x + 1, 3, ln8 * 0.65, '#c4d8f0', 0.9); vl(x - 1, 3, ln8 * 0.35, '#b0c8e8', 0.9); if (x % 3 === 0) { id8 = (t * 0.5 + hsh(x)) % 1; rect(x, 3 + ln8 + id8 * id8 * 40, 1, 2, '#ffffff', pE * (1 - id8)); } } }
    if (gH > 0.01) for (x = 5; x < 123; x++) { var hs8 = M.round(gH * (2.4 + 1.6 * M.sin(x * 0.13) + hsh(x >> 1) * 1.2)); if (hs8 > 0) { vl(x, 51 - hs8, hs8, '#ffffff'); if ((x + hs8) % 4 === 1) px(x, 50 - (x >> 2) % 2, '#b8c8e8'); } }
    var kd8 = k.duskF; k.duskF = 0; hazeOver(k, 14, 44, 0.5 * wd1 * (1 - lR) * (1 - lG)); k.duskF = kd8; 
    /* far rain and flakes, each drop its own decision */
    if (!W3.strip) [['R', pR, 11, 4, 0], ['S', pS, 27, 6, 1], ['N', pN, 22, 0, 0]].forEach(function (b, n) {
      var g = st['by' + n] || (st['by' + n] = []), sl7 = 0.08 + k.wf * 0.62, q, v, cr = mix('#f2f8ff', '#b4c8ff', k.nightF * 0.8), m; if (b[1] <= 0 && !st['bz' + n]) return; st['bz' + n] = 0;
      for (m = 0; m < b[2]; m++) { q = g[m] || (g[m] = { x: rR(0, 128), y: rR(0, 52), z: rU(), ph: rR(0, 6), on: b[1] > 0.99 });
        if (n > 1) { q.y += (4 + q.z * 6) * (b[1] < 0.99 ? 1.6 : 1) * k.dt; q.x += (0.6 + k.wf * 14) * (0.5 + q.z * 0.5) * k.dt; } else { v = (70 + q.z * 28) * (1 + 0.25 * b[4]) * k.dt; q.y += v; q.x += v * sl7; }
        if (q.y > 56) { q.y = -rR(0, 6); q.x = rR(-52 * sl7, 128); q.on = b[1] > 0.99 || rU() < b[1]; } if (q.x > 128) q.x -= 128; if (!q.on) continue; st['bz' + n] = 1;
        if (n > 1) { var fx7 = q.x + M.sin(t * 0.8 + q.ph) * 1.4; ep(fx7, q.y, '#ffffff', 0.6 + q.z * 0.4); if (q.z > 0.6) { ep(fx7 + 1, q.y, '#ffffff', 0.9); ep(fx7, q.y + 1, '#ffffff', 0.7); ep(fx7 + 1, q.y + 1, '#ffffff', 0.5); } } else { var al7 = q.z > 0.84 ? 0.8 : 0.32 + 0.13 * (1 - b[4]) + q.z * 0.16; for (var j7 = 0; j7 < b[3]; j7++) px(q.x - j7 * sl7, q.y - j7, cr, al7 * (1 - j7 / (b[3] + 2)) * (inZone(q.x, q.y) ? 0.6 : 1)); } }
    });
    /* steamed glass: breath, a heart that slowly closes over, a few clear runs */
    var FG = gF; if (FG > 0.01) {
      var wip = lv('wip', tn && page === 'R' && st.age > 2 ? 1 : tn && page === 'R' && z.wip === undefined ? 1 : 0, 0.4), wpz = function (x, y) { var u = (x - 70) / 41, v = (y - 34 + M.sin(x * 0.2) * 1.5) / 19, d = u * u * u * u + v * v * v * v, f = clamp((1.25 - d) * 2.2, 0, 1); return f * clamp((29 + wip * 90 - x) / 6 , 0, 1) * 0.94; }, fm = cafog(), fcol = mix(mix('#b8dade', '#5c8c98', k.duskF), '#305068', k.nightF), h4 = (st.h = page === 'R' && gF < 0.45 ? 0 : st.h + k.dt) % 46, drawn = clamp(h4 / 5, 0, 1), fade = 1 - smooth01(h4, 26, 44), ru2 = st.ru || (st.ru = new Float32Array(W));
      for (x = 0; x < W; x++) ru2[x] = 0; for (i = 0; i < 7; i++) { var rx2 = [12, 21, 44, 49, 108, 114, 119][i], cyc = (st.c * (0.045 + (i % 3) * 0.012) + i * 0.31) % 1, ry = 6 + smooth01(cyc, 0.1, 0.72) * (28 + (i * 11) % 18); ru2[rx2] = ry; ru2[rx2 + 1] = ry - 1; if (cyc > 0.86) { ru2[rx2] = ru2[rx2 + 1] = 0; } }
      for (y = 2; y < 52; y++) for (x = 5; x < 123; x++) { a = fm[y * W + x]; if (ru2[x] > y) a *= 0.3; if (wip > 0) a *= 1 - wip * wpz(x, y); if (a > 0.02) px(x, y, fcol, a * FG); } if (L * (1 - k.d) > 0.05) { a = L * (1 - k.d) * FG; halo(48, 23, 17, '#ffa050', 0.4 * a); halo(108, 24, 17, '#ffa050', 0.4 * a); halo(18, 34, 15, '#ff9850', 0.28 * a); }
      /* the finger clears a line two pixels wide */ var hn = M.floor(drawn * (HEART.length - 1)), clr = mix(T('#3c5c84'), '#203058', 0.35); for (i = 0; i <= hn; i++) { rect(HEART[i][0], HEART[i][1], 2, 2, clr, FG * fade * 0.55); } for (i = 0; i < 2; i++) { x = [27, 34][i]; var dl = fade * smooth01(h4, 7, 17) * (6 + i * 5); vl(x, 33 + i * 4, dl, clr, FG * fade * 0.6); px(x, 33 + i * 4 + dl, '#ffffff', FG * fade * 0.8); }
      for (i = 0; i < 7; i++) { x = [12, 21, 44, 49, 108, 114, 119][i]; if (ru2[x] > 0) { rect(x, ru2[x], 2, 2, '#ffffff', FG * 0.75); px(x + 1, ru2[x] + 2, '#3c5c84', FG * 0.6); } }
    }
    if (gI > 0.01) { var fr2 = ferns(), ic = mix(mix('#ffffff', '#c8e0ff', k.duskF), '#90acec', k.nightF); for (i = 0; i < fr2.length; i++) { var q2 = fr2[i]; if (q2[2] < gI * 1.1) px(q2[0], q2[1], ic, q2[3] * 0.95); } }
    if (SN > 0.05) for (x = 5; x < 123; x++) { var s4 = M.round(SN * (2.4 + 1.3 * M.sin(x * 0.09) + (x < 20 || x > 108 ? 1.5 : 0))); vl(x, 51 - s4, s4, mix(T('#f8f6ff'), '#ffffff', 0.4)); }
    if (gate('W') > 0.02) {
      wW = gate('W') * en(3); var pc2 = (st.c + 7) % 14, pcn = lat('pp', 0, M.floor((st.c + 7) / 14), page === 'W' && st.age > 4 ? 1 : 0), pU = pc2 < 1.1 ? smooth01(pc2, 0, 1.1) - 1 : pc2 > 5.6 ? smooth01(pc2, 5.6, 6.9) : 0; if (pc2 < 7 && pcn) { var pxx = 70 + pU * 95, pyy = 17 + M.abs(pU) * 14, fluy = pU ? 1 : 0, lif = pc2 > 4.6 && !pU ? (pc2 - 4.6) : 0, pp = [A('#fbf6ea'), A('#5c5878'), A('#9c98b0')]; for (x = 0; x < 15; x++) { var cz = fluy ? M.sin(t * 5 + x * 0.25) * 1 + (x - 7) * 0.3 * M.sin(t * 2.6) : -M.max(0, 4 - x) * lif * 0.8 + (x > 10 ? M.sin(t * 5.5 - x * 0.5) * (x - 10) * 0.4 : 0); y = M.round(pyy + x * 0.16 + cz); vl(pxx + x, y, 13, pp[0], wW); if (x > 1 && x < 13) { vl(pxx + x, y + 2, 2, pp[1], wW); if (x < 7) vl(pxx + x, y + 6, 4, pp[2], wW); else { px(pxx + x, y + 6, pp[2], wW); px(pxx + x, y + 8, pp[2], wW); px(pxx + x, y + 10, pp[2], wW); } } } }
      for (i = 0; i < 3; i++) { var lc3 = (st.c * 0.9 + i * 4.3) % 12, lU = lc3 < 1.1 ? lc3 / 1.1 - 1 : lc3 > 6 + i ? (lc3 - 6 - i) / 1.1 : 0; if (lat('pl', i, M.floor((st.c * 0.9 + i * 4.3) / 12), page === 'W' && st.age > 4 ? 1 : 0) && lU < 1) leaf([52, 96, 116][i] + lU * 132, [22, 24, 34][i] - M.abs(lU) * 8, [0.8, -0.8, -1.1][i] + lU * 4 + (lU ? 0 : M.sin(t * 3 + i) * 0.12), 8, 1.4, 0.15, A(['#ff9438', '#e85038', '#ffc040'][i])); }
    }
    /* candle ghost in the black pane */
    fl = M.sin(t * 1.7) * 0.8 + M.sin(t * 0.9 + 1) * 0.6; fh = 6 + M.sin(t * 2.6) * 0.8; CX = 72; if (gP > 0.02) { halo(CX + 5, 27, 15, '#ff9a40', gP * 0.34); for (i = 0; i < 5; i++) hl(M.round(CX + 4 + fl * i * 0.15) - (i < 3 ? 1 : 0), 29 - i, i < 3 ? 3 : 1, '#ffc870', gP * 0.6); rect(CX + 3, 31, 4, 8, '#ffe0b0', gP * 0.22); }
    /* after sundown the pane is half a mirror: the lamp hangs a second time over the street, and a third, and the drink has a ghost */
    var mr = clamp(wk1 * 0.8 + wn1, 0, 1) * (1 - gP) * (1 - 0.5 * lF); if (mr > 0.02) { [[90, 13, 4, 0.55], [100, 16, 3, 0.38], [107, 18, 2, 0.26]].forEach(function (q) { vl(q[0], 4, q[1] - 4, '#c08850', mr * q[3] * 0.4); for (i = 0; i < q[2]; i++) hl(q[0] - i, q[1] + i, i * 2 + 1, '#f0a048', mr * q[3]); hl(q[0] - 1, q[1] + q[2], 3, '#fff0b8', mr * q[3] * 1.4); halo(q[0], q[1] + q[2], q[2] * 2 + 1, '#ff9a3c', mr * q[3] * 0.4); }); if (HS[0].x < 2 && sl[0].id) { rect(84, 32, 10, 5, '#ffd8b0', mr * 0.24); rect(86, 37, 6, 2, '#ffd8b0', mr * 0.24); hl(84, 31, 10, '#fff4dc', mr * 0.5); vl(94, 33, 3, '#fff4dc', mr * 0.35); } }
    /* the room. In the blackout the pendant dies and light comes from the counter */
    var frame = function () {
      for (y = 0; y < 52; y++) for (x = 0; x < W; x++) { var dx = M.max(0, 17 - x, x - 110), dy = M.max(0, 15 - y), dd = M.sqrt(dx * dx + dy * dy), inn = dd < 12 && x >= 5 && x <= 122; if (!inn) px(x, y, dd < 14 && x > 2 && x < 125 ? '#5aa09c' : '#2f7580'); }
      rect(0, 51, W, 2, '#f0b088'); rect(0, 53, W, 11, '#c8705c'); hl(0, 58, W, '#bc6654');
      rect(110, 48, 10, 7, '#e8dcc8'); rect(110, 53, 10, 2, '#c8b8b0'); leaf(115, 48, -2.5, 9, 2, 0.4, '#3fae88'); leaf(115, 48, -0.6, 9, 2, -0.4, '#3fae88'); leaf(115, 48, -1.57, 11, 2.4, 0, '#6ccf9c');
    };
    k.d *= 1 - 0.62 * lS; k.d = lerp(k.d, k.d * 0.8, lR); if (gP > 0.5) blit(layer('cafeC', frame, fall(CX, 44, 62)), k.R, 0.2 + 1.6 * (gP - 0.5)); else blit(layer('cafe', frame, fall(82, 16, 74)), k.R, 1 - 1.6 * gP);
    var R = function (h, l) { return k.R(C(h), (l === undefined ? 0.75 : l)); };
    /* a moving patch of sun, with the shadow of the bars in it */
    if (sun > 0.02) { var px0 = 26 + M.sin(t * 0.09) * 22; for (y = 51; y < 64; y++) for (i = 0; i < 2; i++) hl(M.round(px0 + (y - 51) * 1.1 + i * 23), y, 20, '#ffe08a', sun * 0.5 * (1 - lP * shade(px0 + 22))); }
    /* the lamp is above the counter now: a warm pool under it, shadows running away from it */
    var ev1 = (wk1 + wn1) * (1 - gP); if (ev1 > 0.02) { pool(76, 55, 58, 13, ev1 * 0.55, 1.1, 0.8, 0.4, 51, 63); var shd = function (p, a9) { poly(p, '#3c1a24', a9); }; if (sl[0].id && !HS[0].out) shd([[86, 54], [102, 54], [118, 64], [94, 64]], ev1 * 0.36 * clamp(1 - HS[0].x / 20, 0, 1)); if (sl[1].id && !HS[1].out && sl[1].id !== 'tealight') shd([[52, 55], [74, 55], [66, 61], [38, 61]], ev1 * 0.3 * clamp(1 - HS[1].x / 20, 0, 1)); shd([[111, 54], [120, 54], [128, 60], [128, 64], [122, 64]], ev1 * 0.4); if (AC.cat && AC.cat.x === 0) shd([[14, 53], [32, 53], [18, 58], [0, 58]], ev1 * 0.36); if (sl[2].id && HS[2].x === 0) shd([[16, 55], [20, 55], [2, 63], [-8, 63]], ev1 * 0.3); }
    /* pendant */
    var psw = M.sin(t * 1.5) * (0.3 + 3.2 * lS), pd = [R('#38505e', 0.6), R('#f0a848'), R('#e08a38')]; for (y = 0; y < 6; y++) rect(M.round(75 + psw * y / 8), y, 2, 1, pd[0]); for (i = 0; i < 5; i++) hl(M.round(74 - i + psw * (0.7 + i * 0.06)), 5 + i, 4 + i * 2, i < 2 ? pd[1] : pd[2]); x = M.round(75 + psw); rect(x - 1, 10, 4, 2, mix(pd[1], '#fff0b8', L * (1 - gP))); a = k.lit; k.lit *= 1 - gP; glow(k, x + 1, 11, 13, 0.42); k.lit = a;
    /* what is on the counter today: a hand sets each thing down and a hand takes it away */
    function hand(X, Y, sk, sv, e) { X = M.round(X); Y = M.round(Y); rect(X, Y + 6, 6, 40, R(sv)); vl(X + 5, Y + 6, 40, R(sv, 0.45)); rect(X - 1, Y + 6, 8, 2, R('#ffffff')); rect(X, Y, 6, 6, R(sk)); hl(X + 1, Y - 1, 4, R(sk)); rect(X + (e > 0 ? 5 : -2), Y - 1, 3, 2, R(sk)); rect(X + (e > 0 ? 4 : 0), Y + 1, 2, 2, scl(R(sk), 0.82)); vl(X + (e > 0 ? 0 : 5), Y, 6, scl(R(sk), 0.86)); }
    var SLN = 0, counter = function () { var wC, wO, wR, wN, ia, i, x, y; function it(id) { return sl[SLN].id === id ? 1 : 0; }
    wC = it('iced'); if (wC > 0.02) { /* iced drink, straw and lemon */ rect(94, 26, 2, 12, '#ff6a7c', wC); line(94, 26, 99, 23, '#ff6a7c', wC); line(94, 27, 99, 24, '#ff6a7c', wC); for (y = 33; y < 53; y++) { var gw = 7 - (y - 33) * 0.1, lq = y > 37; hl(91 - gw, y, gw * 2 + 1, lq ? R(y > 46 ? '#ff7048' : y > 41 ? '#ff9048' : '#ffb458') : '#e8fbff', lq ? wC * 0.95 : wC * 0.45); px(91 - gw, y, '#ffffff', wC * 0.8); px(91 + gw, y, '#d0ecf4', wC * 0.7); }
      [[87, 38], [92, 40], [88, 44]].forEach(function (q, n) { var by3 = M.round(M.sin(t * 0.9 + n * 2) * 0.7); rect(q[0], q[1] + by3, 4, 4, '#fff6e0', wC * 0.65); hl(q[0], q[1] + by3, 4, '#ffffff', wC); }); disc(98, 34, 4, R('#ffd840'), wC); disc(98, 34, 2, R('#fff4a0'), wC); vl(88, 40, 9, '#ffffff', wC * 0.5); hl(83, 53, 17, R('#f4f0ea'), wC);
    } wC = it('croissant'); if (wC > 0.02) { hl(52, 53, 23, R('#f4f0ea'), wC); hl(54, 54, 19, R('#c4c8d8'), wC); sprite(['.....ooooo.....', '...oohhohhoo...', '..ohhohhohhoo..', '.oohooohooohoo.', 'dood.......dood', '.dd.........dd.'], { o: R('#e8963c'), h: R('#ffcc78'), d: R('#c87040') }, 56, 47, false, wC); }
    var ia; if ((ia = it('jug')) > 0.02) { /* lemonade */ for (y = 34; y < 53; y++) { var jw = y < 38 ? 5 : 5 + M.sin((y - 38) / 15 * PI * 0.8) * 3, jl = y > 38; hl(91 - jw, y, jw * 2 + 1, jl ? R(y > 48 ? '#f4c848' : '#ffe680') : '#e8fbff', jl ? ia * 0.92 : ia * 0.45); px(91 - jw, y, '#ffffff', ia * 0.8); px(91 + jw, y, R('#e8d8a0'), ia * 0.7); } poly([[86, 34], [83, 33], [86, 37]], '#e8fbff', ia * 0.7); hl(97, 38, 5, '#e8fbff', ia * 0.8); vl(101, 39, 7, '#e8fbff', ia * 0.8); hl(98, 46, 4, '#e8fbff', ia * 0.8); [[88, 42], [93, 46]].forEach(function (q, n) { disc(q[0], q[1] + M.round(M.sin(t * 0.8 + n * 2) * 0.6), 2, R('#ffd030'), ia); px(q[0], q[1] + M.round(M.sin(t * 0.8 + n * 2) * 0.6), R('#fff8c8'), ia); }); rect(89, 32, 2, 4, R('#58b860'), ia); rect(91, 31, 3, 2, R('#7cd070'), ia); vl(88, 41, 9, '#ffffff', ia * 0.55); hl(84, 53, 15, R('#f4f0ea'), ia); }
    if (it('wine')) { /* a glass of red */ for (y = 34; y < 44; y++) { var vw = y < 40 ? 6 - (y < 36 ? 1 : 0) : 6 - (y - 39) * 1.3; hl(91 - vw, y, vw * 2 + 1, y > 37 ? R(y > 41 ? '#8c1c38' : '#c02c4c') : '#e8fbff', y > 37 ? 0.96 : 0.3); px(91 - vw, y, '#ffffff', 0.75); px(91 + vw, y, '#e0d0d8', 0.6); } hl(86, 37, 11, R('#e85c70')); vl(88, 38, 4, R('#ff94a0')); rect(91, 44, 1, 8, '#f0f4ff', 0.85); px(92, 46, '#ffffff', 0.5); hl(86, 52, 11, '#f0f4ff', 0.85); hl(87, 53, 9, R('#d8d0dc')); }
    if (it('pasta')) { /* supper */ hl(50, 54, 29, R('#c4c8d8')); hl(49, 53, 31, R('#fbf6ee')); hl(51, 52, 27, R('#e8e0e4')); for (i = 0; i < 5; i++) { var pw8 = [11, 10, 8, 5, 2][i]; hl(64 - pw8, 51 - i, pw8 * 2, R(i % 2 ? '#ffd878' : '#f0b850')); } for (i = 0; i < 6; i++) px(55 + i * 3, 50 - (i % 3), R('#fff0b0')); hl(60, 46, 8, R('#d8402c')); hl(59, 47, 10, R('#d8402c')); hl(62, 45, 4, R('#f06848')); rect(65, 44, 3, 2, R('#4ca050')); steam(k, 60, 43, 16, 0.4); }
    if (it('tealight')) { /* a small candle in a glass */ rect(59, 46, 9, 7, R('#e88850'), 0.55); vl(59, 45, 8, '#ffe8c8', 0.8); vl(67, 45, 8, '#ffd8a0', 0.6); hl(59, 52, 9, R('#c86c40')); rect(61, 49, 5, 3, R('#fff0d8')); rect(63, 45, 1, 4, '#fff8d0'); px(63 + (M.sin(t * 2.3) > 0.3 ? 1 : 0), 45, '#ffc850'); px(62, 47, '#ffb040'); px(64, 47, '#ffb040'); halo(63, 46, 12, '#ff9a40', 0.42 + 0.04 * M.sin(t * 2.1)); }
    if ((ia = it('biscuits')) > 0.02) { hl(51, 53, 25, R('#8cc4d8'), ia); hl(54, 54, 19, R('#5c98b4'), ia); [[54, 50, 0], [65, 50, 1], [59, 47, 2]].forEach(function (q) { rect(q[0], q[1], 10, 3, R('#d8944c'), ia); hl(q[0] + 1, q[1] - 1, 8, R('#f0b46c'), ia); rect(q[0] + 2 + q[2], q[1], 2, 1, R('#6c4038'), ia); rect(q[0] + 6 - q[2], q[1] + 1, 2, 1, R('#6c4038'), ia); }); }
    if ((ia = it('book')) > 0.02) { poly([[49, 61], [54, 52], [80, 52], [81, 61]], R('#b84458'), ia); poly([[51, 59], [55, 51], [66, 52], [65, 60]], R('#fff6e4'), ia); poly([[66, 60], [67, 52], [78, 51], [79, 59]], R('#f4e8d4'), ia); line(66, 52, 65, 60, R('#c8b09c'), ia); for (i = 0; i < 3; i++) { hl(57 - i, 53 + i * 2, 7, R('#a898a8'), ia); hl(69, 53 + i * 2, i === 2 ? 5 : 8, R('#a898a8'), ia); } vl(72, 58, 5, R('#ffd050'), ia); }
    if ((ia = it('bucket')) > 0.02) { for (y = 43; y < 54; y++) { var bw9 = 8 - (y - 43) * 0.22; hl(98 - bw9, y, bw9 * 2 + 1, R('#94a4bc'), ia); hl(98 - bw9 + 1, y, 3, R('#d0dcec'), ia); hl(98 + bw9 - 2, y, 3, R('#64748c'), ia); } hl(90, 42, 17, R('#e0e8f4'), ia); hl(91, 43, 15, R('#4c6c98'), ia); hl(91, 48, 15, R('#7888a4'), ia); line(90, 43, 93, 50, R('#5c687c'), ia); line(106, 43, 103, 50, R('#5c687c'), ia); var bd = t * 0.62, bdo = lat('bd', 0, M.floor(bd), HS[1].x === 0 && page === 'D' && st.age > 6 ? 1 : 0); bd -= M.floor(bd); if (!bdo) bd = -1; if (bd < 0) {} else if (bd < 0.4) rect(97, 1 + bd * bd * 256, 2, 3, '#e0f4ff', ia); else if (bd < 0.75) { var bq = (bd - 0.4) / 0.35; for (i = -2; i <= 2; i++) if (i) rect(97 + i * (1 + bq * 2), 41 - M.sin(bq * PI) * (6 - M.abs(i) * 1.5), 2, 2, '#e8f8ff', ia * (1 - bq * 0.5)); } else rect(97, 0, 2, M.round((bd - 0.75) * 10), '#e0f4ff', ia); }
    if ((ia = it('tea')) > 0.02) { for (y = 37; y < 53; y++) { hl(86, y, 11, y < 39 ? '#e8fbff' : R(y > 46 ? '#b85c28' : '#e08838'), y < 39 ? ia * 0.5 : ia); px(86, y, '#ffffff', ia * 0.6); px(88, y, '#fff0c8', ia * 0.5); } rect(85, 45, 13, 8, R('#b8c4d8'), ia); hl(85, 45, 13, R('#eef4ff'), ia); for (i = 0; i < 4; i++) { rect(87 + i * 3, 48, 1, 3, R('#7c8cac'), ia); } hl(98, 46, 4, R('#b8c4d8'), ia); vl(101, 46, 5, R('#b8c4d8'), ia); hl(98, 50, 4, R('#b8c4d8'), ia); disc(96, 38, 3, R('#ffd840'), ia); px(96, 38, R('#fff4a0'), ia); line(89, 32, 91, 39, R('#d8e0f0'), ia); hl(82, 53, 20, R('#f4f0ea'), ia); steam(k, 89, 35, 18, 0.55 * ia); }
    if ((ia = it('soup')) > 0.02) { for (y = 44; y < 53; y++) { var sw9 = 12 - M.pow((y - 44) / 8, 2) * 6; hl(90 - sw9, y, sw9 * 2 + 1, R(y === 47 ? '#4c98a8' : '#fbf2e4'), ia); hl(90 + sw9 - 3, y, 4, R('#d0c4cc'), ia); } hl(78, 43, 25, R('#fffaf0'), ia); hl(80, 44, 21, R('#f08030'), ia); hl(83, 44, 5, R('#ffc060'), ia); rect(91, 43, 2, 1, R('#58b058'), ia); line(97, 43, 104, 35, R('#d8e0f0'), ia); line(98, 43, 105, 35, R('#98a4bc'), ia); hl(80, 53, 21, R('#4c98a8'), ia); steam(k, 85, 42, 27, 0.85 * ia); }
    if ((ia = it('bread')) > 0.02) { rect(50, 53, 27, 2, R('#a87048'), ia); hl(50, 53, 27, R('#c89060'), ia); for (y = 44; y < 53; y++) { var lw9 = y < 46 ? 6 + (y - 44) : 8; hl(59 - lw9, y, lw9 * 2, R('#c8783c'), ia); } hl(54, 44, 9, R('#e8a058'), ia); for (i = 0; i < 3; i++) line(53 + i * 4, 47, 55 + i * 4, 44, R('#ffd8a0'), ia); rect(67, 45, 8, 8, R('#c8783c'), ia); rect(68, 46, 6, 6, R('#ffe8c0'), ia); hl(68, 44, 6, R('#c8783c'), ia); px(70, 48, R('#e8c090'), ia); px(72, 50, R('#e8c090'), ia); }
    if ((ia = it('torch')) > 0.02) { /* a torch, just in case */ rect(53, 48, 14, 5, R('#4c5c98'), ia); hl(53, 48, 14, R('#8494d0'), ia); for (i = 0; i < 4; i++) vl(55 + i * 2, 49, 4, R('#34407c'), ia); rect(61, 47, 3, 1, R('#ff6858'), ia); poly([[67, 48], [72, 46], [72, 54], [67, 53]], R('#e8b450'), ia); vl(73, 46, 9, R('#fff4c8'), ia); }
    var hotA = it('cup'); if (hotA > 0.02) { sprite(CUP, { w: R('#fbf4ea'), c: R('#8a4a3a'), v: R('#d0c8d4'), r: R('#e85a50'), s: R('#e4dfe6') }, 84, 43, false, hotA); steam(k, 89, 42, 20, 0.5 * hotA); }
    wO = it('news'); if (wO > 0.02) { /* newspaper */ poly([[50, 61], [55, 52], [80, 52], [79, 61]], R('#f6f2ea'), wO); line(50, 61, 79, 61, R('#c4c0cc'), wO); hl(57, 53, 20, R('#54506c'), wO); hl(57, 54, 20, R('#54506c'), wO); rect(55, 56, 9, 4, R('#8c98b4'), wO); for (i = 0; i < 3; i++) hl(66, 56 + i * 2, 11 - (i === 2 ? 4 : 0), R('#a8a4b4'), wO); }
    var ck = it('cake'); if (ck > 0.02) { /* a slice of strawberry cake, quite still */ hl(51, 53, 25, R('#f4f0ea'), ck); hl(54, 54, 19, R('#c4c8d8'), ck); for (x = 0; x < 16; x++) { y = 44 - M.round(x * 0.12); vl(56 + x, y, 53 - y, R('#ffd890'), ck); vl(56 + x, y, 2, R('#fff6ee'), ck); vl(56 + x, 48, 1, R('#e84c64'), ck); vl(56 + x, 49, 1, R('#fff6ee'), ck); if (x % 5 === 2) vl(56 + x, y + 2, 1, R('#fff6ee'), ck); } vl(71, 43, 10, R('#f8c4a0'), ck); rect(62, 40, 5, 3, R('#f04458'), ck); hl(63, 39, 3, R('#f04458'), ck); px(63, 41, '#ffd0c0', ck); hl(63, 38, 3, R('#5cb468'), ck); }
    wR = it('mug'); if (wR > 0.02) { /* a mug to hold in both hands */ rect(80, 38, 19, 15, R('#3c94a8'), wR); rect(80, 38, 4, 15, R('#68bcc4'), wR); rect(96, 38, 3, 15, R('#2c7890'), wR); hl(80, 37, 19, R('#d8f0ee'), wR); hl(82, 38, 15, R('#6c3c34'), wR); hl(80, 45, 19, R('#fff0d8'), wR); hl(80, 47, 19, R('#fff0d8'), wR); rect(99, 41, 4, 2, R('#3c94a8'), wR); rect(102, 42, 2, 6, R('#3c94a8'), wR); rect(99, 48, 4, 2, R('#3c94a8'), wR); steam(k, 84, 36, 31, 0.85 * wR);
    } wR = it('brolly'); if (wR > 0.02) { /* somebody's wet umbrella */ line(17, 25, 17, 30, R('#a86850'), wR); vl(18, 24, 6, R('#c88860'), wR); hl(15, 23, 4, R('#c88860'), wR); vl(14, 23, 3, R('#c88860'), wR); for (y = 30; y < 55; y++) { var uw = y < 34 ? 2 + (y - 30) : 5 - (y - 34) * 0.22; hl(18 - uw, y, uw * 2 + 1, R('#e84a5c'), wR); hl(18 - uw, y, M.max(1, uw * 0.7), R('#ff8088'), wR); px(18 + uw * 0.4, y, R('#b83450'), wR); } hl(14, 38, 9, R('#b83450'), wR); vl(18, 55, 3, R('#d8c8c0'), wR); }
    wN = it('cocoa'); if (wN > 0.02) { /* cocoa and marshmallows, mittens, a string of lights */ rect(82, 41, 17, 12, R('#e0405a'), wN); rect(82, 41, 3, 12, R('#ff7c88'), wN); rect(96, 41, 3, 12, R('#b83050'), wN); hl(82, 40, 17, R('#fff0ea'), wN); hl(84, 41, 13, R('#7c4638'), wN); rect(99, 43, 3, 2, R('#e0405a'), wN); rect(101, 44, 2, 5, R('#e0405a'), wN); rect(99, 48, 3, 2, R('#e0405a'), wN); [[84, 38], [89, 37], [93, 38]].forEach(function (q, n) { var mb = M.round(M.sin(t * 0.8 + n * 2) * 0.5); rect(q[0], q[1] + mb, 4, 3, R(n === 1 ? '#ffd4dc' : '#ffffff'), wN); }); [[85, 47], [90, 45], [94, 48]].forEach(function (q) { rect(q[0], q[1], 2, 2, R('#fff0ea'), wN); }); steam(k, 86, 36, 20, 0.55 * wN); hl(80, 53, 21, R('#f4f0ea'), wN);
    } wN = it('mittens'); if (wN > 0.02) {
      [[58, 1], [68, -1]].forEach(function (q) { rect(q[0], 47, 7, 6, R('#3c90a8'), wN); rect(q[0] + 1, 45, 5, 2, R('#3c90a8'), wN); rect(q[0] + (q[1] > 0 ? 6 : -1), 49, 2, 3, R('#3c90a8'), wN); rect(q[0], 53, 7, 2, R('#fff0e4'), wN); rect(q[0] + 2, 49, 3, 2, R('#fff0e4'), wN); });
    } 
    if (it('candle')) { /* the candle */ hl(CX - 8, 53, 17, R('#e8c878', 1), 1); hl(CX - 6, 54, 13, R('#a87848', 0.8), 1); rect(CX - 2, 41, 6, 12, R('#fff0cc', 1), 1); vl(CX + 3, 42, 11, R('#e8b880', 0.9), 1); vl(CX - 2, 41, 6, '#fff8e0', 1); rect(CX - 3, 43, 1, 5, R('#fff0cc', 1), 1); halo(CX + 1, 37, 22, '#ffa040', 1 * (0.5 + 0.06 * M.sin(t * 2.1))); for (i = 0; i < M.round(fh) + 1; i++) { var fw2 = i < 2 ? 1 : i < 5 ? 1.4 : 0.4; hl(M.round(CX + 1 + fl * i * 0.16 - fw2), 40 - i, M.round(fw2 * 2) + 1, i < 1 ? '#ff9a30' : '#ffc850', 1); px(CX + 1 + fl * i * 0.16, 40 - i, '#fff8c8', 1); } for (y = 54; y < 62; y++) hl(M.round(CX - 14 + M.sin(y + t) * 1), y, 30, '#ffb860', 1 * 0.13 * (1 - (y - 54) / 9)); }
    };
    if (nR > 0.02) { hl(11, 60, 17, '#c8ecf8', nR * 0.45); hl(9, 61, 22, '#c8ecf8', nR * 0.45); hl(13, 62, 14, '#c8ecf8', nR * 0.35); var dp = t * 0.55, dpo = lat('dp', 0, M.floor(dp), sl[2].id === 'brolly' && HS[2].x === 0 && st.age > 6 ? 1 : 0); dp -= M.floor(dp); if (dpo) { if (dp < 0.25) rect(18, 57 + dp * 12, 1, 2, '#ffffff', 0.9); else { var dr2 = M.round((dp - 0.25) * 9); px(18 - dr2, 61, '#ffffff', 1 - dp); px(18 + dr2, 61, '#ffffff', 1 - dp); } } }
    var ia = 1, Qc = act('cat', page === 'G' || ON('C2 P2 W2 O2 F2 H2 E2 N2 D2 S2'), { out: -38, d: 0, sf: 1, di: 2.2, de: 0.5, v: 17 }); if (!Qc.out && Qc.h > 0.5 && Qc.d) xf(Qc.x, 0, Qc.d < 0 ? 22 : null, function () { var w1 = R('#a49cb4', 0.7), w2 = R('#6c6088', 0.6), w3 = R('#dcd4e0', 0.9), g7 = Qc.x * 0.6; for (i = 0; i < 4; i++) rect([14, 16, 25, 27][i] + M.round(M.sin(g7 + (i === 1 || i === 2 ? PI : 0)) * 1.8), 47, 2, 5, i % 2 ? w1 : w2); rect(13, 41, 16, 6, w1); hl(14, 40, 14, w1); [16, 20, 24].forEach(function (q) { vl(q, 40, 4, w2); }); hl(15, 46, 12, w3); rect(27, 35, 8, 7, w1); rect(27, 33, 2, 2, w1); rect(32, 33, 2, 2, w1); px(28, 34, R('#e8a0a8')); rect(33, 39, 3, 2, w3); px(35, 39, R('#e8a0a8')); rect(32, 37, 1, 2, '#c8f088'); vl(29, 36, 3, w2); for (i = 0; i < 9; i++) rect(12 - (i > 5 ? i - 5 : 0) + M.round(M.sin(t * 1.4 + i * 0.4) * 0.6), 41 - i, 2, 2, i > 6 ? w2 : w1); }); else if (!Qc.out && (st.slp = clamp((st.slp === undefined ? (/[GD]/.test(page) ? 0 : 1) : st.slp) + (!/[GD]/.test(page) && Qc.x === 0 && Qc.h === 0 ? k.dt / 3 : -k.dt), 0, 1)) > 0.6) { var up7 = M.round((1 - smooth01(st.slp, 0.62, 0.95)) * 8), hy7 = -up7, br7 = M.round(M.sin(t * 1.3) * 0.6 + 0.4), n1 = R('#a49cb4', 0.7), n2 = R('#6c6088', 0.6), n3 = R('#dcd4e0', 0.9); for (y = 0; y < 8; y++) { var lw7 = [6, 9, 11, 12, 13, 13, 13, 12][y]; hl(22 - lw7, 44 + y - (y < 4 ? br7 : 0), lw7 * 2 - (y < 3 ? 2 : 0), n1); } if (br7) hl(9, 47, 26, n1); [15, 19, 23].forEach(function (q) { vl(q, 45 - br7, 4, n2); }); hl(12, 51, 22, n2); if (up7) { for (y = 0; y < up7 + 2; y++) hl(23 - y * 0.6, 50 - up7 + y, 9 + y * 0.5, n1); vl(26, 50 - up7, up7, n2); } var hx7 = 26 - (up7 >> 1); rect(hx7, 45 + hy7, 9, 6, n1); rect(hx7, 43 + hy7, 2, 2, n1); rect(hx7 + 6, 43 + hy7, 2, 2, n1); px(hx7 + 1, 44 + hy7, R('#e8a0a8')); hl(hx7 + 1, 48 + hy7, 2, n2); hl(hx7 + 5, 48 + hy7, 2, n2); px(hx7 + 4, 49 + hy7, R('#e8a0a8')); hl(hx7 + 2, 50 + hy7, 5, n3); for (i = 0; i < 9; i++) rect(33 - i * 2, 51, 2, 1, i < 3 ? n2 : n1); } else if (!Qc.out) xf(Qc.x, 0, null, function () { /* a small grey tabby on the sill, back to us; her head goes round to every flash */
      var c1 = R('#a49cb4', 0.7), c2 = R('#6c6088', 0.6), c3 = R('#dcd4e0', 0.9), c4 = R('#e8a0a8', 0.8), want9 = gfl > 0.06 ? (gfx > 24 ? 1 : -1) : M.sin(t * 0.3) > 0.75 ? -1 : 0; st.ch = (st.ch || 0) + (want9 - (st.ch || 0)) * M.min(1, k.dt * 4); var tq = M.abs(st.ch) > 0.25 ? (st.ch > 0 ? 1 : -1) : 0, td = M.abs(st.ch) > 0.7 ? tq : 0, hx9 = 22 + tq;
      for (y = 40; y < 52; y++) { var cw9 = [2, 3, 3, 4, 4, 5, 5, 6, 6, 6, 6, 5][y - 40]; hl(22 - cw9, y, cw9 * 2 + 1, c1, ia); px(22 - cw9, y, c3, ia); px(22 + cw9, y, c2, ia); } vl(22, 41, 8, c2, ia); [43, 46, 49].forEach(function (q, n) { hl(18 - (n > 1 ? 1 : 0), q, 3, c2, ia); hl(24, q, 3, c2, ia); });
      rect(hx9 - 3, 34, 7, 6, c1, ia); rect(hx9 - 4, 35, 9, 4, c1, ia); [-4, 2].forEach(function (q, n) { hl(hx9 + q, 33, 3, c1, ia); hl(hx9 + q + (n ? 1 : 0), 32, 2, c1, ia); px(hx9 + q + (n ? 2 : 0), 31, c1, ia); px(hx9 + q + 1, 33, td ? c4 : c2, ia); });
      if (td) { rect(hx9 + (td > 0 ? 5 : -6), 37, 2, 2, c3, ia); px(hx9 + td * 6, 37, c4, ia); rect(hx9 + td * 2, 35, 2, 2, '#c8f088', ia); px(hx9 + td * 3, 36, '#2a2040', ia); hl(hx9 - td * 3 - 1, 36, 2, c2, ia); } else if (tq) { rect(hx9 + (tq > 0 ? 4 : -5), 37, 2, 2, c1, ia); vl(hx9 - tq * 2, 33, 3, c2, ia); } else { vl(hx9, 33, 3, c2, ia); px(hx9 - 2, 34, c2, ia); px(hx9 + 2, 34, c2, ia); } vl(hx9 - 4, 35, 3, c3, ia);
      /* tail along the sill, its end curling up and over */ hl(27, 50, 9, c1, ia); hl(27, 51, 10, c2, ia); var tc9 = M.sin(t * 1.2); for (i = 0; i < 8; i++) { var ta9 = 1.4 - i * (0.42 + 0.08 * tc9); rect(M.round(36 + M.cos(ta9) * 3), M.round(47.5 + M.sin(ta9) * 3), 2, 2, i > 5 ? c2 : c1, ia); } });
    [2, 1, 0].forEach(function (n) { var q = HS[n], id = sl[n].id; SLN = n; if (id === '') return; if (!q.out) { if (n < 2) xf(0, q.x, null, counter); else xf(q.x, 0, null, counter); } if (q.q === q.x && q.out) return; if (n === 2) { x = M.round(q.q); rect(x - 30, 43, 40, 6, R('#3c8c78')); hl(x - 30, 48, 40, R('#3c8c78', 0.45)); rect(x + 9, 42, 2, 8, R('#ffffff')); rect(x + 11, 43, 5, 6, R('#e8b48c')); rect(x + 16, 44, 4, 4, R('#e8b48c')); } else hand(n ? { news: 75, tealight: 68, pasta: 77, bucket: 86, torch: 60, cake: 74, candle: 78 }[id] || 73 : { iced: 81, wine: 80, tea: 80, soup: 76, mug: 77 }[id] || 79, 49 + q.q, n ? '#c88c68' : '#ffcfa8', n ? '#5c78b8' : '#fbf6ee', n ? -1 : 1); });
    st.fa = clamp((st.fa === undefined ? (page === 'N' ? 1 : 0) : st.fa) + (page === 'N' ? (st.age > 4 ? k.dt : 0) : -k.dt) / 2.5, 0, 1); wN = 1; if (st.fa > 0) xf(0, -17 * (1 - smooth01(st.fa, 0, 1)), null, function () {
      for (i = 0; i < 15; i++) { x = 8 + i * 8; var su2 = ((i * 8 + 4) % 40) / 40, sy3 = (i < 7 ? 5 : 6) + M.sin(su2 * PI) * 6 + (x > 110 ? (x - 110) * 0.5 : 0); if (x < 14) sy3 += 5; if (i) line(x - 8, st.ly, x, sy3, R('#2c5c5c', 0.4), wN); st.ly = sy3; var bt2 = 0.65 + 0.35 * M.sin(t * 1.1 + i * 2.1), bcl = ['#ff7060', '#ffd050', '#60d8b0', '#80b0ff'][i % 4]; rect(x, sy3 + 1, 2, 3, bcl, wN * bt2 * (x < 62 ? 0.75 : 1)); halo(x + 1, M.round(sy3 + 2), 5, bcl, wN * bt2 * 0.35 * (x < 62 ? 0.5 : 1)); } });
  } });

/* 2 frosted cabin --------------------------------------------------------- */
var FROST = null;
function frostMap() {
  if (FROST) return FROST; FROST = new Float32Array(W * H); FROST.n = []; FROST.v = new Float32Array(W * H);
  var PX = [[21, 47], [51, 77], [81, 107]], PY = [[7, 25], [29, 46]];
  PX.forEach(function (a, n) { PY.forEach(function (b, m) { for (var y = b[0]; y < b[1]; y++) for (var x = a[0]; x < a[1]; x++) {
    var ux = M.min(x - a[0], a[1] - 1 - x), uy = M.min(y - b[0], b[1] - 1 - y), an = M.atan2(uy + 0.5, ux + 0.5), low = y > (b[0] + b[1]) / 2, right = x > (a[0] + a[1]) / 2;
    var sz = [7, 5, 6, 8, 5.5, 8.5][(n * 2 + m + (right ? 1 : 0)) % 6] + (low === (m === 1) ? 1.5 : -3) - (m ? 0 : 2), d = M.pow(M.pow(ux, 1.35) + M.pow(uy, 1.35), 1 / 1.35);
    var rb = M.sin(an * 14 + (ux > uy ? 0.6 : 0)), fe = 1.8 * M.max(0, rb); FROST.v[y * W + x] = rb > 0.55 ? 1 : 0; FROST[y * W + x] = clamp(1.02 - (d - fe) / (sz * 2), 0.001, 1);
  } }); });
  for (var i = 0; i < FROST.length; i++) if (FROST[i] > 0.2) FROST.n.push(i);
  return FROST;
}
W3.add({ id: 'frostedcabin', name: 'Frosted Cabin', how: 'Skiers and a horse sleigh pass outside while candlelight breathes over the log walls; frost feathers grow in cold and snow and melt in rain, storm bends the pines',
  ev: [{ id: 'deer', mean: 700, dur: 26, night: true }, { id: 'meteor', mean: 900, dur: 5, night: true, ok: function (q) { return q.night && q.clear; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, sw = M.sin(k.sw) * k.wf * 2.4, F = frostMap();
    skyFill(k, 0, 38, 7); wStars(k, 4, 28, 60, 12); orb(k, [70, 14], [64, 31], [70, 15], 4); wClouds(k, 2, k.cloudy ? 3 : 1);
    var far = [[36, 17, 0.7], [66, 12, 0.6], [96, 22, 0.8]], mc = mix(T('#7c90c4'), k.sky[2], 0.2);
    for (x = 16; x < 112; x++) { var md = scl(mc, 0.88), ph = peaksH(far, x), h = M.round(ph[0]); for (y = 38 - h; y < 38; y++) px(x, y, y < 38 - h + 5 + (x % 5 > 2 ? 1 : 0) && h > 8 ? T('#f2f5ff') : (x > far[ph[1]][0] ? md : mc)); }
    e = evIn(c, 'meteor'); if (e) for (i = 0; i < 12; i++) px(100 - e.p * 60 + i, 8 + e.p * 14 - i * 0.25, '#ffffff', env(e.p, 0.15, 0.7) * (1 - i / 12)); evEnd();
    rect(0, 38, W, 14, T('#e6eefb')); for (x = 0; x < W; x++) if (M.sin(x * 0.07) > 0) px(x, 38 + M.round(2 * M.sin(x * 0.07)), T('#c8d6f0'));
    for (i = 0; i < 9; i++) pine(22 + i * 11, 39, 11 + (i * 5) % 6, mix(T('#4c8c94'), k.sky[2], 0.18), null, sw * 0.5, k.sa > 0.3 ? T('#e8f0ff') : null);
    e = evIn(c, 'deer');
    if (e) { var dx = M.round(lerp(24, 92, e.p)), dc = T('#b0604c'), da = env(e.p, 0.08, 0.92), lg = M.floor(e.tt * 1.6) % 2; sprite(['.......a.a', '........aa', '........dd', '........ddd', '.ddddddddd', 'wdddddddd.', '.ddddddd..', '.d.....d..', lg ? '.d.....d..' : 'd.....d...', lg ? '.d.....d..' : 'd.....d...'], { d: dc, a: T('#e8c0a0'), w: '#ffffff' }, dx, 34, false, da); } evEnd();
    var st = c.st.cab || (c.st.cab = { c: 0 }), ga = 1 - k.stm; st.c += k.dt; var pc0 = st.c % 28, V = function (h) { return mix(T(h), h, 0.3 * k.nightF); };
    pine(30, 48, 25, T('#2f7470'), T('#5aa090'), sw, k.sa > 0.3 ? T('#f0f5ff') : null); pine(43, 47, 17, T('#3a8478'), null, sw * 0.8, k.sa > 0.3 ? T('#f0f5ff') : null); pine(103, 48, 22, T('#2f7470'), T('#5aa090'), sw, k.sa > 0.3 ? T('#f0f5ff') : null);
    if (pc0 < 12 && ga > 0.02) { /* horse and sleigh, close under the window */
      x = M.round(lerp(14, 152, pc0 / 12)); var gl = M.sin(st.c * 5), hc4 = V('#a85c48'), hd = V('#7c4050'), gy = 46, hb = gl > 0 ? 1 : 0, rd2 = V('#e0384c'), gd = V('#f0c050');
      rect(x - 40, gy - 13, 3, 10, rd2, ga); rect(x - 38, gy - 8, 17, 6, rd2, ga); rect(x - 22, gy - 10, 3, 6, rd2, ga); hl(x - 37, gy - 8, 15, gd, ga); hl(x - 41, gy, 24, gd, ga); px(x - 17, gy - 1, gd, ga); vl(x - 35, gy - 2, 2, gd, ga); vl(x - 24, gy - 2, 2, gd, ga);
      [[-35, '#3c94c4', '#f4f0ff'], [-29, '#f0b848', '#3c9c78']].forEach(function (p) { rect(x + p[0], gy - 13, 5, 5, V(p[1]), ga); rect(x + p[0], gy - 16, 4, 3, V('#ffd4b8'), ga); rect(x + p[0], gy - 17, 4, 1, V(p[2]), ga); });
      line(x - 24, gy - 11, x - 2, gy - 12, hd, ga); rect(x - 13, gy - 11 + hb, 14, 6, hc4, ga); hl(x - 12, gy - 11 + hb, 12, V('#c87c5c'), ga); poly([[x - 3, gy - 9 + hb], [x + 1, gy - 17 + hb], [x + 5, gy - 16 + hb], [x + 2, gy - 7 + hb]], hc4, ga); rect(x + 2, gy - 17 + hb, 7, 3, hc4, ga); px(x + 2, gy - 18 + hb, hc4, ga); px(x + 5, gy - 16 + hb, '#2a2040', ga); line(x - 3, gy - 10 + hb, x + 1, gy - 17 + hb, hd, ga); rect(x - 15, gy - 10 + hb, 2, 6, hd, ga); vl(x - 5, gy - 11 + hb, 6, gd, ga);
      [-12, -9, -3, -1].forEach(function (lx, n) { tline(x + lx, gy - 5, x + lx + M.round(gl * (n % 2 ? 3 : -3)), gy, 2, n % 2 ? hc4 : hd, ga); });
    } else if (pc0 > 13 && ga > 0.02) for (i = 0; i < 3; i++) { /* skiers carving past, large and near */
      var su = (pc0 - 13 - i * 3) / 8; if (su <= 0 || su >= 1) continue; x = M.round(lerp(114, 12, su) + M.sin(su * 13 + i) * 4); y = M.round(43 + su * 3); var kc = V(['#e8405c', '#2c8cc8', '#f0a030'][i]), tn = M.cos(su * 13 + i) > 0 ? 1 : 0;
      for (var q0 = 2; q0 < 16; q0++) px(x + 4 + q0, y + 1 - q0 * 0.2, T('#a8c0ea'), ga * (1 - q0 / 16)); hl(x - 7, y + 1, 14, V('#4a4a88'), ga); px(x - 8, y, V('#4a4a88'), ga); rect(x - 1, y - 4, 4, 5, V('#4a5098'), ga); rect(x - 3 + tn, y - 10, 6, 6, kc, ga); hl(x - 3 + tn, y - 7, 6, V('#ffffff'), ga * 0.7); rect(x - 2 + tn, y - 13, 4, 3, V('#ffd4b8'), ga); rect(x - 2 + tn, y - 15, 4, 2, kc, ga); line(x - 3, y - 7, x - 7 + tn, y, V('#6a6a90'), ga); rect(x + 6, y - 1, 3, 2, '#ffffff', ga * 0.8); px(x + 9, y - 2, '#ffffff', ga * 0.6);
    }
    hazeOver(k, 24, 44, 0.6); beyond(c, k, 16, 4, 112, 48, 46); glass(c, k, 21, 7, 107, 45, 32);
    /* frost level follows cold */
    var z = c.st.fro || (c.st.fro = { v: k.snow ? 0.8 : 0.3 }), tg = k.snow ? 0.64 : k.rain ? 0.14 : lerp(0.5, 0.26, k.d); z.v += (tg - z.v) * (1 - M.exp(-k.dt * 0.35));
    var fc = mix(mix('#f4fbff', '#ffe0dc', k.duskF * 0.6), '#a4b6f8', k.nightF * 0.75), FN = F.n, thr = 1 - z.v;
    for (i = 0; i < FN.length; i++) { var q = FN[i], fv = F[q] - thr; if (fv > 0) px(q % W, (q / W) | 0, fc, M.min(0.85, 0.16 + fv * 1.5 + F.v[q] * 0.22) * (ZONE[q] ? 0.7 : 1)); }
    blit(layer('cabin', function () {
      for (y = 0; y < H; y++) { var ly = (y + 3) % 11; hl(0, y, W, ly < 1 ? '#a05a50' : ly < 3 ? '#e0957a' : ly > 8 ? '#b86a5a' : '#cc7c66'); }
      rect(17, 3, 94, 45, '#f4ead8'); for (y = 7; y < 46; y++) for (x = 21; x < 107; x++) if (!((x > 46 && x < 51) || (x > 76 && x < 81) || (y > 24 && y < 29))) hole(x, y);
      hl(21, 24, 86, '#e8dcc8'); rect(17, 47, 94, 1, '#cdbcae'); rect(12, 48, 104, 4, '#f8eedc'); hl(12, 51, 104, '#c4a49c');
      /* books and pine cone on the sill */ rect(29, 45, 13, 3, '#4c94a4'); rect(30, 42, 11, 3, '#e8a848'); hl(29, 45, 13, '#78b8c0');
      /* candle holder */ rect(86, 46, 12, 2, '#e8b450'); rect(90, 34, 5, 12, '#ffc864'); vl(94, 34, 12, '#e89c50'); vl(90, 34, 7, '#fff0c0'); rect(92, 32, 1, 2, '#6a4a60'); rect(97, 43, 3, 3, '#e8b450');
    }, fall(92, 32, 72)), k.R, 1 + k.lit * (0.13 * M.sin(t * 1.9) + 0.09 * M.sin(t * 3.1 + 1)));
    /* curtains */
    for (var s = 0; s < 2; s++) for (y = 3; y < 47; y++) { var u = (y - 3) / 44, CT = c.ctab || (c.ctab = {}), wd = M.round(y < 30 ? 14 - 8 * M.pow(u / 0.61, 1.6) : 6 + (y - 30) * 0.3), mv = M.round(M.sin(k.sw * 0.7 + y * 0.09) * k.wf * 2.2 * u); for (i = 0; i < wd + mv; i++) { x = s ? 114 - i : 13 + i; var cc = i % 5 < 1 ? '#c83c50' : (y > 28 && y < 31 ? '#f4c860' : '#e8586a'); var cl = M.round(clamp(1 - M.abs(x - 92) / 72, 0, 1) * (1 + k.lit * (0.13 * M.sin(t * 1.9) + 0.09 * M.sin(t * 3.1 + 1))) * 15), ck = cc + cl; px(x, y, CT[ck] || (CT[ck] = k.R(C(cc), cl / 15))); } }
    rect(9, 2, 110, 2, k.R(C('#e8b450'), 0.4));
    var fl = M.sin(t * 1.9) * 0.9 + M.sin(k.sw) * k.wf * 1.6, fh = 6 + M.round(M.sin(t * 3.1 + 1) * 0.8), fv2 = 0.75 + 0.25 * k.lit; glow(k, 92 + fl, 30, 17, 0.42 + 0.08 * M.sin(t * 1.9)); for (i = 0; i < fh; i++) { var fw = i < 3 ? 1 : 0, fx = M.round(92 + fl * i / fh * 1.4); hl(fx - fw, 33 - i, fw * 2 + 1, i < 2 ? '#ff9a30' : '#ffb840', fv2); px(fx, 33 - i, i < 4 ? '#fff0a8' : '#ffd060', fv2); }
  } });

/* 3 greenhouse ------------------------------------------------------------ */
W3.add({ id: 'greenhouse', name: 'Greenhouse', how: 'Great leaves and hanging baskets sway under arched glass; rain streams down the vault and shines the path, snow caps it, storm swings the baskets under the lamps',
  ev: [{ id: 'wren', mean: 500, dur: 18, ok: function (q) { return !q.night; } }, { id: 'mist', mean: 600, dur: 16, night: true }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, VX = 70, VY = 36;
    skyFill(k, 0, 40, 6, function (col) { return mix(col, '#a8f0d8', 0.16 * k.dayF); }); wStars(k, 0, 28, 34, 9); orb(k, [84, 12], [84, 28], [84, 12], 4); wClouds(k, 0, k.cloudy ? 3 : 1);
    /* trees beyond the glass */
    for (i = 0; i < 14; i++) crown(i * 10 + M.round(M.sin(k.sw + i) * k.wf), 34 + (i * 7) % 5, 5, mix(T('#6cb0a0'), k.sky[2], 0.32), mix(T('#88c8ac'), k.sky[2], 0.3)); rect(0, 38, W, 26, T('#6cb0a0'));
    hazeOver(k, 20, 44, 0.6); beyond(c, k, 0, 0, 128, 44, 42);
    /* snow resting on the vault shoulders */
    if (k.sa > 0.08) for (x = 18; x < 123; x++) { var ax = M.abs(x - VX) / 53; if (ax < 1) { var ay = 38 - 32 * M.sqrt(1 - ax * ax), sn = k.sa * (3.5 + 3 * ax + M.sin(x * 0.4)); for (y = M.max(0, M.floor(ay - sn)); y < ay + 1; y++) ep(x, y, T('#f4f8ff'), 0.95); } }
    glass(c, k, 0, 2, 127, 40, 34);
    blit(layer('green', function () {
      var S = [1.3, 0.84, 0.52, 0.3], cr = ['#e8f8ee', '#d4f0e4', '#c0e4dc', '#b4dcd4'];
      /* purlins */
      [-2.75, -2.25, -1.57, -0.9, -0.4].forEach(function (a) { line(VX + M.cos(a) * 62 * 0.3, VY + M.sin(a) * 38 * 0.3 + 2, VX + M.cos(a) * 62 * 1.35, VY + M.sin(a) * 38 * 1.35 + 2, '#b4dcd4'); });
      /* beds and path */ poly([[VX - 6, 43], [VX + 6, 43], [140, 52], [140, 64], [-10, 64], [-10, 52]], '#2f8a74');
      poly([[VX - 6, 45], [VX + 6, 45], [VX + 34, 64], [VX - 34, 64]], '#e8c4a8'); for (i = 0; i < 4; i++) { y = 47 + i * i * 1.5 + i; hl(VX - 7 - (y - 45) * 1.4, y, 14 + (y - 45) * 2.8, '#d4a894'); }
      for (var j = 3; j >= 0; j--) {
        var s = S[j], hw = 62 * s, th = j < 2 ? 2 : 1, yb = M.min(H, M.round(VY + 28 * s));
        for (var a = 0; a <= PI; a += 0.006) rect(M.round(VX - M.cos(a) * hw), M.round(VY + 2 - M.sin(a) * 38 * s), th, th, cr[j]);
        rect(M.round(VX - hw), VY + 2, th, yb - VY, cr[j]); rect(M.round(VX + hw), VY + 2, th, yb - VY, cr[j]);
        /* planting between arches */
        var rr = [9, 7, 5, 3][j], n, gx, gy;
        for (var sd = -1; sd <= 1; sd += 2) for (n = 0; n < 3; n++) { gx = VX + sd * (hw * (0.98 - n * 0.27) + (j ? 0 : -6)); gy = yb - 1 - (2 - n) * rr * 0.35; var g = [['#2f9470', '#4cb884'], ['#3ba47c', '#74cc88'], ['#54b48c', '#8cd898'], ['#7cc8a4', '#a4e0b0']][j]; disc(M.round(gx), M.round(gy), rr - n, g[0]); disc(M.round(gx - 1), M.round(gy - rr * 0.35), M.max(1, rr - 3 - n), g[1]); if (j < 3) { var fcol = [['#ff7a94', '#ffb848'], ['#ffd060', '#ff8a6a'], ['#ff94b4', '#ffe080']][j][(n + (sd > 0 ? 1 : 0)) % 2]; rect(M.round(gx + 1), M.round(gy - rr + 2), 2, 2, fcol); rect(M.round(gx - rr * 0.6), M.round(gy - 2), 2, 2, fcol); } }
      }
      /* end wall with a round-topped door */
      rect(VX - 6, 36, 13, 10, '#f0fcf4'); disc(VX, 35, 6, '#f0fcf4'); for (y = 31; y < 45; y++) for (x = VX - 4; x <= VX + 4; x++) if ((x - VX) * (x - VX) + M.max(0, 35 - y) * M.max(0, 35 - y) < 19 && x !== VX) hole(x, y);
    }, fall(70, 30, 70)), k.R);
    wetMir(k, 46, 17, 0.4, 50, 92);
    /* lamps down the nave */
    [[70, 9, 3], [70, 20, 2]].forEach(function (l) { vl(l[0], 0, l[1] - l[2], k.R(C('#c0dcd4'), 0.5)); disc(l[0], l[1], l[2], mix(k.R(C('#fff4d8'), 0.6), '#ffe9a0', k.lit)); glow(k, l[0], l[1], l[2] * 4, 0.42); });
    /* hanging pots */
    [[101, 21, 1], [41, 25, 0.7]].forEach(function (p, n) {
      var so = M.round(M.sin(k.sw * 0.8 + n) * (0.8 + k.wf * 2.4 + 2.5 * k.stm)), bx = p[0] + so, by = p[1], w = n ? 4 : 6, L = 0.85;
      line(p[0], n ? 5 : 0, bx - w + 1, by, k.R(C('#e8dcc0'), L)); line(p[0], n ? 5 : 0, bx + w - 1, by, k.R(C('#e8dcc0'), L));
      for (i = 0; i < (n ? 4 : 6); i++) hl(bx - w + M.floor(i / 2), by + i, w * 2 + 1 - M.floor(i / 2) * 2, k.R(C(i < 2 ? '#f0946c' : '#d8705a'), L));
      disc(bx, by - 1, n ? 3 : 4, k.R(C('#48b47c'), L));
      hl(bx - w, by - 3, w * 2 + 1, k.R(C('#48b47c'), L)); rect(bx - 2, by - 5, 2, 2, k.R(C('#ff8ab0'), L)); rect(bx + 2, by - 4, 2, 2, k.R(C('#ffd060'), L)); for (i = -1; i <= 1; i += 2) { var ln = i > 0 ? (n ? 6 : 10) : 4; for (y = 0; y < ln; y++) { var lx = bx + i * (w - 0) + M.round(M.sin(k.sw * 0.8 + n - y * 0.12) * k.wf * y * 0.2), gc = k.R(C(y % 3 ? '#48b47c' : '#84d88c'), L); rect(lx + (y % 4 < 2 ? 0 : 1) - 1, by + y, 2, 1, gc); }  }
    });
    e = evIn(c, 'wren');
    if (e) { /* flies in, rests on the door arch, flies on */
      var fi = smooth01(e.p, 0, 0.2), fo = smooth01(e.p, 0.75, 1), rest = fi > 0.98 && fo < 0.02, wx = M.round(70 - (1 - fi) * 44 + fo * 34), wy = M.round(24 - (1 - fi) * 6 - fo * 14 + (rest && M.sin(e.tt * 1.9) > 0.7 ? -1 : 0)), wa2 = env(e.p, 0.06, 0.92), wc2 = '#e8784c', wd = '#b0506c';
      disc(wx, wy, 3, wc2, wa2); rect(wx - 2, wy + 1, 5, 2, '#ffe8c0', wa2); disc(wx + 3, wy - 3, 2, wc2, wa2); hl(wx + 6, wy - 3, 2, '#ffd060', wa2); px(wx + 4, wy - 4, '#2a2850', wa2);
      line(wx - 3, wy - 1, wx - 6, wy - 4, wd, wa2); line(wx - 3, wy, wx - 6, wy - 3, wd, wa2); if (rest) { hl(wx - 2, wy, 3, wd, wa2); vl(wx, wy + 3, 2, '#ffd060', wa2); } else rect(wx - 2, M.sin(e.tt * 9) > 0 ? wy - 6 : wy, 3, 5, wd, wa2);
    } evEnd();
    e = evIn(c, 'mist');
    if (e) { /* overhead watering: fine drops through a low drifting haze */
      var ma = env(e.p, 0.2, 0.75), fu = e.tt * 3; for (y = 26; y < 50; y++) { var mv = M.sin((y - 26) / 24 * PI) * 0.17 * ma; for (i = 0; i < 3; i++) { var mc2 = 32 + i * 22 + M.sin(e.tt * 0.35 + i * 2 + y * 0.12) * 5, mh = 13 + 4 * M.sin(y * 0.2 + i * 1.7); hl(M.round(mc2 - mh), y, M.round(mh * 2), '#eafcff', mv); } }
      for (i = 0; i < 22; i++) { var mp = (fu * 0.09 + hsh(i * 3)) % 1; rect(M.round(18 + hsh(i) * 70 + k.wf * 6 * mp), M.round(20 + mp * 28), 1, 2, '#ffffff', ma * 0.7 * env(mp, 0.15, 0.7)); }
    } evEnd();
    /* drips from the ribs */
    var dz = c.st.drp || (c.st.drp = [{ x: 58, y0: 13 }, { x: 84, y0: 15 }, { x: 98, y0: 27 }, { x: 36, y0: 24 }].map(function (d, n) { d.w = n * 1.7 + 1; d.v = 0; d.y = d.y0; return d; }));
    dz.forEach(function (d) { if (d.w > 0) { d.w -= k.dt * (k.rain ? 1.6 : 1); d.v = 0; d.y = d.y0; if (d.w < 1.5) rect(d.x, d.y0, 2, 1, '#e8fcff', 0.8); if (d.w < 0.6) px(d.x, d.y0 + 1, '#e8fcff', 0.8); } else { d.v += 60 * k.dt; d.y += d.v * k.dt; rect(d.x, d.y, 1, 3, '#e8fcff', 0.85); if (d.y > 56) d.w = rR(3, 8); } });
    /* foreground leaves */
    var sway = M.sin(k.sw * 0.6) * (0.03 + k.wf * 0.14), LC = function (h, l) { return k.R(C(h), l); };
    leaf(126, 66, -2.45 + sway, 36, 6, -0.25, LC('#1f8a78', 0.45), LC('#5cc49c', 0.5)); leaf(130, 60, -2.0 + sway * 0.8, 33, 6, -0.5, LC('#2ea080', 0.5), LC('#80dca4', 0.6));
    leaf(-4, 68, -0.85 + sway, 34, 7, 0.25, LC('#1f8a78', 0.4), LC('#38a488', 0.4)); leaf(-6, 60, -1.15 + sway * 0.8, 26, 6, 0.7, LC('#2ea080', 0.45), LC('#54b890', 0.5));
  } });

/* 4 attic skylight -------------------------------------------------------- */
var SKYP = [[44, 4], [120, 4], [102, 43], [26, 43]];
W3.add({ id: 'atticskylight', name: 'Attic Skylight', how: 'The telescope swings to follow clouds by day and a bright planet by night as the stars wheel; under overcast it is parked, rain runs down the slanted pane and snow piles on its edge',
  ev: [{ id: 'meteor', mean: 500, dur: 5, night: true, ok: function (q) { return q.night && !q.rain; } }, { id: 'balloon', mean: 800, dur: 34, ok: function (q) { return q.day || q.dusk; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, st = c.st.att;
    if (!st) { var r = rng(41); st = c.st.att = { a: 0.4, s: grid(420, function () { return { d: 3 + M.sqrt(r()) * 62, a: r() * TAU, b: r() }; }) }; }
    st.a += k.dt * 0.045;
    skyFill(k, 0, 46, 9);
    var sa = clamp((0.1 - k.el) * 3, 0, 1) * k.su;
    if (sa > 0.02) {
      st.s.forEach(function (s, n) { var X = 78 + M.cos(s.a + st.a) * s.d, Y = 24 + M.sin(s.a + st.a) * s.d, a = sa * (0.45 + s.b * 0.55); ep(X, Y, s.b > 0.85 ? '#ffe8c0' : '#dce4ff', a); if (n % 21 === 0) { ep(X + 1, Y, '#ffffff', a); ep(X, Y + 1, '#ffffff', a); ep(X + 1, Y + 1, '#ffffff', a); } });
    }
    orb(k, [98, 14], [48, 34], [98, 15], 5);
    /* big soft clouds */
    var cn = 3, ca = 0.95 * (1 - k.nightF) * (1 - k.ov), trk = null, cc = mix(mix('#ffffff', '#ffb8a0', k.duskF * 0.7), '#5a68b4', k.nightF * 0.85), cs = mix(mix('#cfe0f6', '#d87aa0', k.duskF * 0.7), '#3c4890', k.nightF); if (k.ov > 0.02) wClouds(k, 2, 1, 42); st.cl = (st.cl || 0) + k.dt * (5 + k.wf * 14);
    for (i = 0; i < cn; i++) { x = M.round((st.cl * (1 - i * 0.18) + i * 62 + 52) % 172 - 34); if (i === 0) trk = [x + 10, 22]; y = [27, 14, 36, 20, 31, 9][i]; var B = [[0, 0, 5], [7, -3, 7], [15, 0, 6], [21, 2, 4]]; B.forEach(function (b) { disc(x + b[0], y + b[1] + 2, b[2], cs, ca); }); B.forEach(function (b) { disc(x + b[0], y + b[1], b[2] - 1, cc, ca); }); }
    if (sa > 0.02) { var pa = st.a * 1.6 + 3.4, pX = 78 + M.cos(pa) * 30, pY = 27 + M.sin(pa) * 17; rect(M.round(pX) - 1, M.round(pY) - 1, 3, 3, '#ffd890', sa); hl(M.round(pX) - 3, M.round(pY), 7, '#ffd890', sa * 0.6); if (k.nightF > 0.5) trk = [pX, pY]; }
    e = evIn(c, 'balloon'); if (e) { var bx = M.round(lerp(28, 92, e.p)), by = M.round(38 - e.p * 20 + M.sin(e.tt * 0.6)), ba = env(e.p, 0.1, 0.9); disc(bx, by, 6, T('#1f9cb0'), ba); rect(bx - 2, by - 6, 4, 13, T('#fff2c8'), ba); hl(bx - 3, by + 7, 7, T('#1f7c98'), ba); vl(bx - 2, by + 8, 2, T('#7a4a5a'), ba); vl(bx + 2, by + 8, 2, T('#7a4a5a'), ba); rect(bx - 2, by + 10, 5, 3, T('#a85a4a'), ba); } evEnd();
    e = evIn(c, 'meteor'); if (e) for (i = 0; i < 18; i++) ep(90 - e.p * 60 + i, 8 + e.p * 26 - i * 0.43, '#ffffff', env(e.p, 0.12, 0.7) * (1 - i / 18)); evEnd();
    beyond(c, k, 26, 2, 122, 44, 40); glass(c, k, 34, 4, 126, 42, 52, -0.46);
    if (k.sa > 0.05) for (x = 24; x < 106; x++) { var sh = M.round(k.sa * (6 + 2 * M.sin(x * 0.11) + (x < 44 ? (44 - x) * 0.15 : 0))); for (y = 0; y < sh; y++) px(x + y * 0.46, 43 - y, T(y > sh - 2 ? '#ffffff' : '#e0eafc')); }
    blit(layer('attic', function () {
      /* sloped ceiling boards */
      for (y = 0; y < 50; y++) for (x = 0; x < W; x++) { var b = ((x + y * 0.46 + 200) % 15) | 0; px(x, y, b < 1 ? '#a884b0' : '#bc98c0'); }
      poly([[40, 1], [126, 1], [105, 47], [19, 47]], '#f6e8d8'); poly([[104, 47], [125, 1], [127, 1], [107, 48]], '#9a78a8');
      poly(SKYP, hole); tline(80, 4, 62, 43, 2, '#f6e8d8'); rect(19, 45, 86, 2, '#d8bcb4');
      /* knee wall and floor */
      rect(0, 49, W, 2, '#e8c0a8'); rect(0, 51, W, 13, '#b87890'); 
      /* globe on a chest */
      rect(2, 46, 20, 9, '#d87858'); rect(2, 46, 20, 2, '#f09a70'); rect(10, 49, 4, 3, '#f0c860'); disc(12, 36, 6, '#58b0c8'); rect(8, 32, 5, 4, '#8cd08c'); rect(12, 37, 4, 3, '#8cd08c'); rect(9, 43, 7, 3, '#e8b450'); vl(12, 42, 2, '#e8b450');
      /* telescope */
      tline(93, 40, 84, 62, 2, '#8a5a68'); tline(94, 40, 103, 62, 2, '#8a5a68'); tline(94, 41, 94, 60, 2, '#a86a70');

    }, function (x, y) { return clamp(1.1 - M.abs(y - 49) / 40, 0, 1); }), k.R);
    /* telescope tube, turning to keep its target; parked low under cloud */
    var goal = k.ov > 0.5 || !trk ? -0.55 : M.atan2(clamp(trk[1], 6, 32) - 41, clamp(trk[0], 46, 122) - 94); if (goal > 0) goal -= TAU; st.ta = st.ta === undefined ? goal : st.ta + clamp(goal - st.ta, -0.42 * k.dt, 0.42 * k.dt);
    var ux = M.cos(st.ta), uy = M.sin(st.ta), Q = function (h) { return k.R(C(h), 0.75); }; tline(94 - ux * 12, 41 - uy * 12, 94 + ux * 15, 41 + uy * 15, 5, Q('#e8b048')); tline(94 + ux * 11, 41 + uy * 11, 94 + ux * 19, 41 + uy * 19, 7, Q('#f4cc70')); tline(94 + ux * 19, 41 + uy * 19, 94 + ux * 20, 41 + uy * 20, 7, Q('#c07848')); tline(94 - ux * 15, 41 - uy * 15, 94 - ux * 12, 41 - uy * 12, 3, Q('#c07848')); tline(94 - ux * 10 + uy * 1.5, 41 - uy * 10 - M.abs(ux) * 1.5, 94 + ux * 10 + uy * 1.5, 41 + uy * 10 - M.abs(ux) * 1.5, 1, Q('#ffe4a0')); rect(91, 40, 6, 4, Q('#c07848'));
    /* string lights along the lower beam */
    var BC = ['#ffd070', '#ff9a70', '#ffe49a', '#ff8aa0'], pxx = -1;
    for (x = 0; x < W; x++) { y = 45 + M.round(5 * M.sin((x % 32) / 32 * PI)); px(x, y, k.R(C('#6a4a78'), 0.4)); }
    for (i = 0; i < 16; i++) { x = i * 8 + 3; if (x > 82 && x < 108) continue; y = 46 + M.round(5 * M.sin((x % 32) / 32 * PI)); var tw = 0.85 + 0.15 * M.sin(t * 0.9 + i * 1.9); rect(x, y, 2, 2, mix(k.R(C(BC[i % 4]), 0.5), BC[i % 4], k.lit * tw)); glow(k, x, y, 5, 0.36 * tw); }
  } });

/* 5 submarine porthole ---------------------------------------------------- */
W3.add({ id: 'submarineporthole', name: 'Submarine Porthole', how: 'A silver school wheels past the port; overcast turns the water dim green, rain pocks the surface above with rings and bubble trails, snow is thick marine snow, a storm sends fish to shelter in a hard current',
  ev: [{ id: 'whale', mean: 900, dur: 30, night: true }, { id: 'turtle', mean: 700, dur: 26, ok: function (q) { return !q.night; } }],
  draw: function (c, o) {
    var k = begin(c, o), t = k.t, i, x, y, e, CX = 72, CY = 30, R0 = 27, st = c.st.sub || (c.st.sub = { u: 0, b: 0, w: 0, r: 0 });
    st.u += k.dt * (4 + 22 * k.stm + 2 * k.wf); st.b += k.dt; st.w += k.dt * (0.55 + 0.2 * k.ra); st.r += k.dt * 0.9;
    var rock = M.sin(st.r) * k.stm, tilt = rock * 0.13, day = clamp((k.el + 0.2) / 0.75, 0, 1), lf = clamp(0.18 + 0.82 * day, 0, 1) * (1 - 0.12 * k.ov - 0.08 * k.ra - 0.14 * k.stm), b;
    var top = mix(mix('#1c3c9c', '#62d8e0', lf), '#f08aa0', k.duskF * 0.4), bot = mix('#141c62', '#1a78b0', lf);
    /* overcast above: dim green water; rain: silver-blue; snow: milky; storm: churning slate */
    function wa3(ct, cb, a) { top = mix(top, mix(ct, '#1c2c6c', 0.62 * (1 - day)), a); bot = mix(bot, mix(cb, '#121a50', 0.62 * (1 - day)), a); }
    if (k.ov > 0.01) wa3('#6cb898', '#2c7068', 0.92 * k.ov); if (k.sno > 0.01) wa3('#a8c8e0', '#5080a8', k.sno); if (k.ra > 0.01) wa3('#78a4cc', '#2c5488', k.ra); if (k.stm > 0.01) wa3('#5a6ca0', '#283464', k.stm);
    for (b = 0; b < 10; b++) rect(40, 2 + b * 6, 66, 6, mix(top, bot, b / 9));
    if (k.fl > 0.02) for (b = 0; b < 8; b++) rect(40, 2 + b * 5, 66, 5, '#dcdcff', k.fl * 0.5 * (1 - b / 8));
    /* light shafts, only under open sky */
    if (k.su > 0.02) for (i = 0; i < 4; i++) { var sx = 52 + i * 15 + M.sin(t * 0.3 + i * 1.8) * 8, sa = 0.24 * lf * k.su * (0.7 + 0.3 * M.sin(t * 0.5 + i * 2)); for (y = 2; y < 50; y++) hl(M.round(sx - y * 0.32), y, M.round(3 + y * 0.12), '#e8fff0', sa * (1 - y / 54)); }
    if (k.su > 0.02) for (i = 0; i < 6; i++) { x = M.round(48 + i * 9 + M.sin(t * 0.6 + i) * 3); hl(x, 4 + (i % 2) * 2, 5, '#f0fff8', (0.4 * lf + 0.1) * k.su); }
    /* rain: the surface seen from below, pocked with spreading rings that drag bubble trails down */
    if (k.ra > 0.02) {
      var sfc = mix('#e4f4ff', '#7c98dc', 1 - day), sy0 = 15; for (x = 42; x < 102; x++) { var yb = M.round(sy0 + M.sin(x * 0.2 + st.w * 3) * (1 + 0.8 * k.stm) + M.sin(x * 0.09 - st.w * 2) * 1.5 * k.stm + (x - CX) * tilt); vl(x, 0, yb, mix(top, sfc, 0.42), k.ra); vl(x, yb, 1 + (M.sin(x * 0.2 + st.w * 3) > 0.3 ? 1 : 0), sfc, k.ra); }
      for (i = 0; i < 9; i++) { var ru = t * (0.55 + 0.25 * k.stm) + hsh(i * 4.7), rc = M.floor(ru), rf = ru - rc, rx = 50 + hsh(i * 2.9 + rc * 1.3) * 44, ry = 5 + hsh(i * 6.1 + rc * 2.1) * 8, rw = 1 + rf * 7, ra = k.ra * (1 - rf); for (x = -M.round(rw); x <= rw; x++) { var ey = M.sqrt(M.max(0, 1 - x * x / (rw * rw))) * rw * 0.36; px(rx + x, ry - ey, '#ffffff', ra); px(rx + x, ry + ey, '#ffffff', ra); } for (var bj = 0; bj < 5; bj++) { var by = sy0 + 1 + rf * 26 - bj * 4; if (by > sy0) rect(M.round(rx + M.sin(bj * 1.7 + rf * 6) + k.stm * bj), M.round(by), bj < 2 ? 2 : 1, bj < 2 ? 2 : 1, '#f0fbff', ra * (1 - bj * 0.14)); } }
    }
    e = evIn(c, 'whale');
    if (e) { var wx = lerp(118, 10, e.p), wy = 22 + M.sin(e.tt * 0.4) * 2, wc = mix('#28408c', '#3c7cac', lf), wa = env(e.p, 0.08, 0.92); for (i = -18; i <= 22; i++) { var u = (i + 18) / 40, hh = 7.5 * M.pow(M.sin(PI * M.min(1, u * 0.86 + 0.08)), 0.8) * (u > 0.65 ? 1 - (u - 0.65) * 2 : 1); for (y = -M.round(hh); y <= M.round(hh * 0.7); y++) px(wx + i, wy + y + M.round(M.sin(e.tt * 1.1) * u * u * 2), y > hh * 0.25 && u < 0.6 ? mix(wc, '#c8e8f0', 0.4) : wc, wa); } var ty = wy + M.round(M.sin(e.tt * 1.1) * 2); rect(M.round(wx + 22), M.round(ty - 1), 3, 2, wc, wa); rect(M.round(wx + 25), M.round(ty - 4), 3, 3, wc, wa); rect(M.round(wx + 25), M.round(ty + 1), 3, 3, wc, wa); leaf(wx - 5, wy + 4, 1.1, 9, 2, 0.3, wc); px(wx - 13, wy, '#e8f4ff', wa); } evEnd();
    /* seabed mounds and kelp; kelp streams flat in a storm current */
    var rk = mix(mix('#2c2c78', '#3a7ca0', lf), bot, 0.4 * k.ov); for (x = 42; x < 104; x++) { y = M.round(51 - 4 * M.sin(x * 0.11 + 1) - 2 * M.sin(x * 0.27) + (x - CX) * tilt); vl(x, y, 62 - y, rk); }
    [48, 53, 91, 96].forEach(function (kx, n) { var kh = 17 + (n * 7) % 9, X = kx, Y = 53 + (kx - CX) * tilt; for (y = 0; y < kh; y++) { var f = y / kh, an = k.stm * 1.25 * M.min(1, f * 3) + M.sin(st.b * (0.9 + 1.1 * k.stm) - y * 0.22 + n) * (0.35 + 0.12 * k.stm) * f + k.wf * 0.2; X += M.sin(an); Y -= M.cos(an); rect(M.round(X), M.round(Y), 2, k.stm > 0.5 ? 2 : 1, mix(mix('#1f4a80', '#2f9c80', lf), '#9adc88', f * 0.5 * lf)); if (y % 4 === 2) rect(M.round(X) + (y % 8 < 4 ? 2 : -2), M.round(Y), 2, 1, mix('#2a5c8c', '#54c088', lf)); } });
    /* a boulder where fish hide out the storm */
    disc(60, 53 + M.round((60 - CX) * tilt), 6, mix(rk, '#8c9cc8', 0.25)); disc(58, 50 + M.round((58 - CX) * tilt), 3, mix(rk, '#b0c0e0', 0.35));
    /* lamp beam */
    var bl = k.lit * (1 - k.d * 0.75); if (bl > 0.02) for (x = 0; x < 52; x++) { var hw = 3 + x * 0.24, a0 = 0.34 * bl * (1 - x / 56); vl(100 - x, M.round(46 - x * (0.36 + tilt) - hw), M.round(hw * 2), '#fff0b8', a0); }
    function fsh(X, Y, d, col, bel, big, al) { X = M.round(X); Y = M.round(Y); var inb = bl > 0.05 && M.abs(Y - (46 - (100 - X) * 0.36)) < 4 + (100 - X) * 0.24, m = inb ? 0.95 : 0.3 + 0.7 * lf, a = scl(col, m), bb = scl(bel, m); if (big) sprite(['...oo...', 'o.oooo..', 'oooooeo.', 'ooooooo.', 'o.bbbb..'], { o: a, b: bb, e: '#20284a' }, X - 4, Y - 2, d < 0, al); else { hl(X - 1, Y, 4, a, al); hl(X, Y + 1, 2, bb, al); px(X - (d > 0 ? 2 : -3), Y - 1, a, al); px(X - (d > 0 ? 2 : -3), Y + 1, a, al); } }
    /* the school wheels as one tilted ring that drifts round the port; it scatters before a storm */
    var fa = 1 - k.stm, NF = 22, cx2 = 72 + M.sin(st.w * 0.37) * 7, cy2 = 26 + M.sin(st.w * 0.29 + 1) * 3 + 4 * k.ra; if (fa > 0.02) for (var ps2 = 0; ps2 < 2; ps2++) for (i = 0; i < NF; i++) {
      var an2 = st.w * 0.95 + i / NF * TAU + hsh(i) * 0.25, sn2 = M.sin(an2), cs2 = M.cos(an2); if ((sn2 > 0 ? 1 : 0) !== ps2) continue; var rr = 1 - 0.55 * hsh(i * 3.1 + 2), X = M.round(cx2 + cs2 * 23 * rr), Y = M.round(cy2 + sn2 * 13 * rr + cs2 * 4), dd = -sn2, m2 = 0.35 + 0.65 * lf, inb2 = bl > 0.05 && M.abs(Y - (46 - (100 - X) * 0.36)) < 4 + (100 - X) * 0.24; if (inb2) m2 = 1;
      var fb1 = scl(ps2 ? '#f8feff' : '#98d0ea', m2), fb2 = scl(ps2 ? '#9cd4f4' : '#6cacd8', m2), fd1 = dd > 0 ? 1 : -1; if (M.abs(dd) < 0.32) { rect(X, Y - 1, 2, 3, fb1, fa); continue; }
      hl(X - 1, Y - 1, 3, fb1, fa); hl(X - 2, Y, 5, fb1, fa); hl(X - 1, Y + 1, 3, fb2, fa); vl(X - 3 * fd1, Y - 1, 3, fb2, fa); if (ps2) px(X + fd1, Y, '#20305c', fa); }
    for (i = 0; i < 4; i++) { var fu = (st.w * 9 + i * 34) % 136 + 4, fX = fu, fY = 41 + (i * 3) % 7 + M.sin(t * 0.7 + i * 2) * 1.5, hx = 66 + i * 7, hy = 48 + (i % 2) * 3 + M.sin(t * 1.4 + i); fsh(lerp(fX, hx, k.stm), lerp(fY, hy, k.stm), k.stm > 0.5 ? -1 : 1, i % 2 ? '#ffb840' : '#ff8a50', '#fff0c0', 1); }
    e = evIn(c, 'turtle'); if (e) { var tx = M.round(lerp(38, 106, e.p)), ty2 = M.round(26 - e.p * 8 + M.sin(e.tt * 0.8) * 1.5), ta = env(e.p, 0.08, 0.92), fl2 = M.round(M.sin(e.tt * 1.8) * 3); var tl = 0.4 + 0.6 * lf, sk = scl('#ffe08a', tl), sd = scl('#2f9468', tl), sh2 = scl('#84dc8c', tl); leaf(tx + 4, ty2 + 2, 1.9 + fl2 * 0.16, 10, 1.6, 0.4, sk); leaf(tx - 5, ty2 + 2, 2.6 - fl2 * 0.08, 5, 1.2, 0, sk); for (i = -4; i <= 2; i++) { var tw = M.round(8 * M.sqrt(1 - i * i / 20)); hl(tx - tw, ty2 + i, tw * 2 + 1, i < -2 ? sh2 : sd, ta); } rect(tx - 5, ty2 - 2, 3, 2, sh2, ta); rect(tx, ty2 - 2, 3, 2, sh2, ta); rect(tx - 2, ty2 + 1, 3, 1, sh2, ta); hl(tx - 7, ty2 + 3, 14, sk, ta); rect(tx + 8, ty2 - 2, 5, 4, sk, ta); px(tx + 11, ty2 - 1, '#2a2850', ta); } evEnd();
    /* drifting silt; snow is thick marine snow sinking past; storm drives it sideways in streaks */
    var si = M.round(6 + k.haze * 14); for (i = 0; i < si; i++) { x = 44 + ((hsh(i) * 60 + st.u * (0.5 + hsh(i * 7) * 0.5)) % 60); y = 4 + (hsh(i * 5) * 52 + t * (0.6 + hsh(i) * 1.6)) % 52; px(x, y, '#f0fbff', 0.4 + 0.3 * lf); }
    if (k.sno > 0.02) for (i = 0; i < 74; i++) { var z = hsh(i * 9.1); x = 44 + (hsh(i) * 60 + M.sin(t * 0.5 + i) * 2 + t * (0.5 + z)) % 60; y = 1 + (hsh(i * 5) * 58 + t * (2 + z * 4)) % 58; rect(M.floor(x), M.floor(y), z > 0.45 ? 2 : 1, z > 0.45 ? 2 : 1, '#ffffff', k.sno * (0.5 + z * 0.45)); }
    if (k.stm > 0.02) for (i = 0; i < 20; i++) { x = 40 + (hsh(i) * 80 + st.u * (1.2 + hsh(i * 3))) % 80 - 10; y = 18 + hsh(i * 5) * 34 + (x - CX) * tilt + M.sin(x * 0.12 + i) * 2; hl(M.round(x), M.round(y), 5 + (i % 3) * 2, '#d8e8ff', k.stm * 0.5); }
    if (k.haze > 0.3) rect(42, 0, 64, 60, mix('#2a5090', '#7cb8b4', lf), k.haze * 0.35);
    /* bubbles */
    for (i = 0; i < 4; i++) { var bp = (st.b * 0.11 + i / 4) % 1; rect(M.round(80 + M.sin(bp * 11 + i) * 2 + bp * k.wf * 10), M.round(52 - bp * 50), 2, 2, '#c8f4ff', 0.7 * (1 - bp * 0.5)); px(M.round(80 + M.sin(bp * 11 + i) * 2 + bp * k.wf * 10), M.round(52 - bp * 50), '#ffffff', 0.8); }
    blit(layer('sub', function () {
      rect(0, 0, W, H, '#5a9cac'); rect(0, 20, 44, 1, '#4a8898'); rect(26, 20, 2, 44, '#4a8898'); rect(106, 10, 1, 54, '#4a8898'); rect(0, 53, W, 11, '#4a8898');
      /* port ring */
      for (y = 0; y < H; y++) for (x = 36; x < 110; x++) { var d = M.sqrt((x - CX) * (x - CX) + (y - CY) * (y - CY)); if (d < R0) hole(x, y); else if (d < R0 + 2) px(x, y, '#8a5a50'); else if (d < R0 + 7.5) px(x, y, (x - CX) + (y - CY) < -8 ? '#f4c470' : (x - CX) + (y - CY) > 14 ? '#c88850' : '#e0a458'); else if (d < R0 + 9) px(x, y, '#427c90'); }
      for (i = 0; i < 12; i++) { var a = i / 12 * TAU + 0.26; x = M.round(CX + M.cos(a) * 31.5); y = M.round(CY + M.sin(a) * 31.5); rect(x - 1, y - 1, 2, 2, '#fff0c0'); hl(x - 1, y + 1, 3, '#a86848'); }
      /* pipes, valve wheel */
      rect(5, 20, 4, 44, '#e08868'); vl(5, 20, 44, '#f8b090'); rect(3, 46, 8, 3, '#f0c070'); rect(9, 27, 14, 3, '#e08868'); hl(9, 27, 14, '#f8b090'); ring(20, 35, 7, '#f05858', 1, 2); hl(14, 35, 13, '#f05858'); vl(20, 29, 13, '#f05858'); disc(20, 35, 2, '#ffd080');
      /* gauge */
      disc(117, 27, 9, '#e0a458'); disc(117, 27, 7, '#fff4e0'); arc(117, 27, 6, -0.6, 0.7, '#f05858', 1, 2); arc(117, 27, 6, 2.4, 4.6, '#58b89c', 1, 2); rect(115, 36, 4, 18, '#e08868'); vl(115, 36, 18, '#f8b090');
      rect(110, 44, 14, 6, '#e0a458'); 
    }, function (x, y) { return M.max(fall(117, 26, 46)(x, y), fall(14, 36, 40)(x, y) * 0.75); }), k.R);
    var na = -2.2 + k.wf * 2.6 + M.sin(t * 0.7) * 0.15 + rock * 0.5; tline(117, 27, 117 + M.cos(na) * 5, 27 + M.sin(na) * 5, 1, k.R(C('#4a3a6a'), 0.3)); rect(116, 26, 2, 2, '#e85050');
    rect(112, 46, 3, 2, mix(k.R(C('#58b89c'), 0.5), '#70ffb0', k.lit)); rect(118, 46, 3, 2, mix(k.R(C('#c86a5a'), 0.5), '#ff9a50', k.lit)); glow(k, 113, 47, 5, 0.25, '#50ff90'); glow(k, 119, 47, 5, 0.3);
    glow(k, 117, 27, 13, 0.22);
    /* glass glint */
    var gl = st.gl; if (!gl) { gl = st.gl = []; for (y = 0; y < 30; y++) for (x = 46; x < 72; x++) { var gd = M.sqrt((x - CX) * (x - CX) + (y - CY) * (y - CY)), ga2 = M.atan2(CY - y, CX - x); if (gd > 21.5 && gd <= 23.5 && ga2 > 0.36 && ga2 < 1.16) gl.push(x, y); } } for (i = 0; i < gl.length; i += 2) px(gl[i], gl[i + 1], '#ffffff', 0.28);
  } });

/* 6 garden screen --------------------------------------------------------- */
W3.add({ id: 'gardenscreen', name: 'Garden Screen', how: 'A bamboo fountain fills and tips, maple leaves fall over raked gravel and a small bird visits; rain pours off the eave and rings the ground, snow caps stones and lantern, a bronze bell swings in the storm',
  ev: [{ id: 'crane', mean: 700, dur: 14 }, { id: 'leafgust', mean: 500, dur: 14, night: true, ok: function (q) { return !q.snow; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, sn = clamp(k.sa * 1.6, 0, 1), wh = T('#f6f9ff');
    skyFill(k, 0, 28, 6); wStars(k, 4, 22, 40, 21); orb(k, [83, 12], [58, 20], [83, 12], 4); wClouds(k, 3, k.cloudy ? 3 : 1);
    /* hills */
    var h1 = mix(T('#8cbcc0'), k.sky[2], 0.35), h2 = T('#5ca49c'); for (x = 30; x < 110; x++) { vl(x, M.round(20 - 4 * M.sin(x * 0.06 + 1)), 12, h1); vl(x, M.round(25 - 2 * M.sin(x * 0.13)), 9, h2); }
    e = evIn(c, 'crane'); if (e) { var bx = M.round(lerp(36, 100, e.p)), by = M.round(20 - e.p * 6), f = M.sin(e.tt * 3), ba = env(e.p, 0.1, 0.9); hl(bx - 4, by, 9, '#ffffff', ba); px(bx + 5, by - 1, '#ff5a5a', ba); hl(bx - 7, by + 1, 3, '#5a5a78', ba); for (i = 0; i < 6; i++) hl(bx - 2 - (i >> 1), by - M.round(f * i), 4, i > 3 ? '#8a90b0' : '#ffffff', ba); } evEnd();
    /* garden wall with tiled cap */
    rect(30, 29, 80, 7, T('#f0dcc0')); rect(30, 27, 80, 2, mix(T('#6880a4'), wh, sn)); for (x = 32; x < 110; x += 4) rect(x, 29, 2, 1, T('#586c94')); hl(30, 35, 80, T('#d0b4a4'));
    /* gravel */
    var g1 = mix(T('#e8e0dc'), wh, sn * 0.8), g2 = mix(T('#c4bccb'), T('#d8e2f2'), sn);
    rect(30, 36, 80, 18, g1);
    var rx1 = 56, ry1 = 43, rx2 = 76, ry2 = 40;
    var gm = c.st.grv; if (!gm) { gm = c.st.grv = []; for (y = 36; y < 54; y++) for (x = 30; x < 110; x++) { var d1 = M.sqrt((x - rx1) * (x - rx1) / 3.2 + (y - ry1) * (y - ry1)), d2 = M.sqrt((x - rx2) * (x - rx2) / 3 + (y - ry2) * (y - ry2)), dd = M.min(d1 - 3, d2 - 2), on; if (dd < 6.5) on = ((dd + 20) % 2.6) < 1.1; else on = (y - 36) % 3 === 1; if (on) gm.push(x, y); } }
    for (i = 0; i < gm.length; i += 2) px(gm[i], gm[i + 1], g2);
    /* stones */
    function stone(X, Y, a, b2, col) { for (var j = -b2; j <= 1; j++) { var w = M.round(a * M.sqrt(1 - (j < 0 ? j * j / (b2 * b2 + 1) : 0))); hl(X - w, Y + j, w * 2 + 1, j < -b2 + 1 + M.round(sn * 2) && sn > 0.1 ? wh : j < -b2 + 2 ? mix(col, '#ffffff', 0.25) : col); } hl(X - a, Y + 2, a * 2 + 1, scl(g1, 0.78)); }
    stone(76, 40, 5, 3, T('#7c88a8')); stone(54, 43, 7, 6, T('#6c7c9c')); stone(62, 44, 4, 3, T('#8490ac')); hl(48, 44, 7, T('#6cb488'));
    /* lantern */
    var LX = 90, lc = T('#98a0b8'), ld = scl(lc, 0.8), on = k.lit; hl(LX - 1, 26, 3, lc); hl(LX - 3, 28, 7, lc); hl(LX - 2, 27, 5, lc); hl(LX - 6, 30, 13, ld); hl(LX - 5, 29, 11, lc); if (sn > 0.1) { hl(LX - 5, 28, 11, wh); hl(LX - 2, 26, 5, wh); hl(LX - 3, 27, 7, wh); }
    rect(LX - 4, 31, 9, 6, lc); rect(LX - 2, 32, 5, 4, mix(scl(lc, 0.6), '#ffd070', on)); hl(LX - 5, 37, 11, ld); rect(LX - 2, 38, 5, 8, lc); vl(LX + 2, 38, 8, ld); hl(LX - 5, 46, 11, ld); hl(LX - 4, 47, 9, lc); glow(k, LX, 34, 12, 0.5);
    /* tipping bamboo: fills from the spout, drops, pours, knocks back */
    var sg = c.st.sgd || (c.st.sgd = { c: 2 }); sg.c += k.dt * (1 + 0.5 * k.ra); var sc0 = sg.c % 6.5, tip = smooth01(sc0, 4.4, 4.9) * (1 - smooth01(sc0, 5.7, 6.2)), sa3 = lerp(-2.55, -3.75, tip), gb = T('#74b46c'), gbh = T('#b8dc88'), wt = T('#bcecff'), px0 = 50, py0 = 44;
    hl(38, 50, 13, T('#8490b0')); hl(38, 51, 13, T('#64749c')); hl(39, 49, 11, wt); var mxx = px0 + M.cos(sa3) * 8, myy = py0 + M.sin(sa3) * 8; rect(38, 31, 2, 19, T('#a8705c')); rect(38, 33, 6, 2, gbh); vl(42, 35, tip > 0.4 ? 14 : 4, wt); vl(43, 35, tip > 0.4 ? 14 : 3, wt, 0.7);
    tline(mxx, myy, px0 - M.cos(sa3) * 6, py0 - M.sin(sa3) * 6, 3, gb); tline(mxx, myy - 1, px0 - M.cos(sa3) * 5, py0 - M.sin(sa3) * 5 - 1, 1, gbh); rect(M.round(px0 - M.cos(sa3) * 2), M.round(py0 - M.sin(sa3) * 2) - 1, 1, 3, scl(gb, 0.7)); rect(px0 - 1, py0 + 1, 3, 6, T('#a8705c'));
    if (tip > 0.7) { rect(M.round(mxx) - 1, M.round(myy), 2, 50 - M.round(myy), '#ffffff', 0.85); } if (tip > 0.5 || sc0 > 5.7) { var rw2 = M.round(((sc0 * 1.6) % 1) * 6); hl(43 - rw2, 49, rw2 * 2, '#ffffff', 0.7); }
    /* a bird that keeps coming back: lantern top, then the wall, then away */
    var bc3 = (sg.b = (sg.b || 0) + k.dt) % 17, bA = (1 - k.ra) * (1 - k.sno) * clamp(k.d * 4 - 0.6, 0, 1), P0 = [[34, 12], [90, 22], [90, 22], [57, 23], [57, 23], [36, 8]], TT = [0, 2.2, 7, 8.4, 12.5, 14.8]; for (i = 0; i < 5; i++) if (bc3 >= TT[i] && bc3 < TT[i + 1]) { var fu2 = (bc3 - TT[i]) / (TT[i + 1] - TT[i]), mvn = i % 2 === 0; if (!mvn) fu2 = 0; var su3 = fu2 * fu2 * (3 - 2 * fu2); bird(lerp(P0[i][0], P0[i + 1][0], su3), lerp(P0[i][1], P0[i + 1][1], su3) - (mvn ? M.sin(su3 * PI) * 5 : (M.sin(t * 2.3) > 0.7 ? 1 : 0)), i === 0 || (!mvn && M.sin(t * 0.9) > 0.2 && i === 1) ? 1 : -1, T('#4a86cc'), T('#fff0d8'), mvn, t, bA * (i === 4 ? 1 - su3 * 0.6 : 1)); }
    /* maple */
    var MT = function (h) { return mix(T(h), h, 0.5 * k.lit * (1 - k.d)); }, tc = MT('#7a5470'), sw = M.sin(k.sw * 0.8) * (0.7 + k.wf * 1.6 + 1.6 * k.stm) - 2.5 * k.stm; tline(108, 48, 106, 30, 3, tc); tline(106, 32, 98, 18, 2, tc); tline(106, 34, 112, 20, 2, tc);
    [[106, 11, 6, 0], [112, 16, 6, 0], [108, 23, 5, 0], [101, 17, 5, 1], [98, 11, 4, 1], [103, 25, 4, 1], [95, 17, 4, 2], [92, 13, 3, 2], [104, 7, 4, 1], [97, 23, 3, 2], [90, 19, 2, 2], [88, 14, 2, 1]].forEach(function (m) {
      var ox = M.round(sw * (0.5 + m[3] * 0.4)), mc = MT(['#c42c48', '#e4484a', '#ff7850'][m[3]]), hc3 = MT(['#e4484a', '#ff7850', '#ffa868'][m[3]]); disc(m[0] + ox, m[1], m[2], mc); hl(m[0] - m[2] - 1 + ox, m[1] + 1, m[2] * 2 + 3, mc); if (m[2] > 2) { hl(m[0] - m[2] + 1 + ox, m[1] - m[2] + 2, m[2], hc3); hl(m[0] - m[2] + 1 + ox, m[1] - 1, m[2] - 1, hc3); px(m[0] - 1 + ox, m[1] + 2, hc3); }
      if (sn > 0.15) hl(m[0] + ox - m[2] + 2, m[1] - m[2], m[2] * 2 - 3, wh), hl(m[0] + ox - m[2] + 1, m[1] - m[2] + 1, m[2] * 2 - 1, wh, sn);
    });
    /* falling leaves, a steady few plus the gust event */
    e = evOf(c, 'leafgust'); var st = c.st.gdn || (c.st.gdn = { u: 0 }); st.u += k.dt * (0.09 + k.wf * 0.16);
    var bn = 9 + M.round(8 * k.stm), ln = bn + (e ? 12 : 0); for (i = 0; i < ln; i++) { var ga = i < bn ? 1 - k.sno * 0.8 : env(e.p, 0.15, 0.8), lu = (st.u * (i < bn ? 1 : 2) + i * 0.27) % 1; x = 102 - hsh(i) * 14 - lu * (26 + k.wf * 40 + (i < bn ? 0 : 20)) + M.sin(lu * 14 + i) * 3; y = 18 + lu * (20 + hsh(i * 3) * 14); rect(M.round(x), M.round(y), 2, M.sin(lu * 22 + i) > 0 ? 2 : 1, T(i % 2 ? '#e8484c' : '#ff8a50'), ga * env(lu, 0.1, 0.85)); }
    hazeOver(k, 16, 40, 0.7); beyond(c, k, 34, 5, 108, 53, 34);
    wetMir(k, 37, 16, 0.2, 36, 107); rings(k, 58, 104, 39, 51, 7);
    /* eave drips in rain */
    if (k.wet > 0.1) for (i = 0; i < 7; i++) { var dp = (t * (0.9 + 0.5 * k.stm) + hsh(i * 9)) % 1; x = 40 + i * 11; if (dp < 0.55) rect(x, M.round(6 + dp * dp * 150), 1, 3, '#e8f6ff', k.wet * 0.9); else { var rr = (dp - 0.55) * 9; hl(M.round(x - rr), 51, M.max(1, M.round(rr * 2)), '#ffffff', k.wet * (1 - dp) * 1.2); } }
    /* screens: paper backlit by lamps */
    blit(layer('shoji', function () {
      function pan(x0, w, op) { rect(x0, 5, w, 49, '#f8ecd8'); for (x = x0 + 9; x < x0 + w - 3; x += 11) rect(x, 5, 1, 49, '#e2ccb8'); for (y = 13; y < 46; y += 11) hl(x0, y, w, '#e2ccb8'); rect(op < 0 ? x0 + w - 3 : x0, 5, 3, 49, '#b4705c'); rect(x0, 46, w, 8, '#c88068'); hl(x0, 46, w, '#b4705c'); }
      pan(0, 36, -1); pan(107, 21, 1);
      rect(0, 0, W, 5, '#b4705c'); hl(0, 4, W, '#985a58'); rect(0, 54, W, 10, '#d09478'); hl(0, 54, W, '#ecb490'); hl(0, 59, W, '#bc8070');
      /* low table with tea on the right */ rect(66, 57, 26, 2, '#a85a58'); rect(69, 59, 2, 4, '#a85a58'); rect(87, 59, 2, 4, '#a85a58'); rect(72, 52, 8, 5, '#4c9ca0'); rect(80, 53, 2, 2, '#4c9ca0'); hl(74, 51, 4, '#78c4bc'); rect(84, 54, 4, 3, '#fff0dc');
    }, function (x, y) { return M.max(fall(8, 34, 52)(x, y), fall(120, 34, 44)(x, y), 0.25); }), k.R);
    /* bronze bell with a paper strip */
    var cs = M.sin(k.sw * 0.9) * (1.4 + k.wf * 3 + 3 * k.stm) - 4 * k.stm, cx = 72, cb = M.round(cs * 0.2), B0 = k.R(C('#b87048'), 0.7), B1 = k.R(C('#e8a868'), 0.8), B2 = k.R(C('#8a4c48'), 0.6); vl(cx, 5, 2, B2);
    hl(cx - 1 + cb, 7, 3, B1); for (i = 0; i < 5; i++) { hl(cx - 2 + cb, 8 + i, 5, B0); px(cx - 1 + cb, 8 + i, B1); px(cx + 2 + cb, 8 + i, B2); } hl(cx - 3 + cb, 13, 7, B1); hl(cx - 2 + cb, 10, 5, B2);
    for (i = 0; i < 3; i++) px(cx + cb + cs * i * 0.1, 14 + i, B2); for (i = 0; i < 9; i++) rect(M.round(cx - 1 + cb + cs * (0.3 + i * 0.13)), 17 + i, 3, 1, k.R(C(i === 1 || i === 7 ? '#e85a5c' : '#fffaf0'), 0.8));
  } });

/* 7 kitchen window -------------------------------------------------------- */
W3.add({ id: 'kitchenwindow', name: 'Kitchen Window', how: 'A gingham half-curtain billows at the open casement and the kettle steams; blossom drifts from the garden tree, rain runs down the pane, storm swings the pans and thrashes the tree',
  ev: [{ id: 'bird', mean: 500, dur: 16, ok: function (q) { return !q.night && !q.storm; } }, { id: 'rabbit', mean: 700, dur: 18, night: true, ok: function (q) { return !q.storm; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, j, x, y, e, sn = clamp(k.sa * 1.6, 0, 1), wh = T('#f4f8ff');
    skyFill(k, 0, 32, 6); wStars(k, 2, 24, 40, 63); orb(k, [62, 14], [64, 24], [62, 14], 4); wClouds(k, 3, k.cloudy ? 3 : 1);
    /* two lines of hills, lawn, picket fence, path */
    var h1 = mix(T('#88b4cc'), k.sky[2], 0.3), h2 = mix(T('#6cbc9c'), wh, sn * 0.6), lw = mix(T('#8cd088'), wh, sn), pt = mix(T('#f0d0a8'), wh, sn * 0.7);
    for (x = 8; x < 120; x++) { vl(x, M.round(25 - 5 * M.sin(x * 0.045 + 0.4)), 14, h1); vl(x, M.round(30 - 3 * M.sin(x * 0.06 + 3.4)), 10, h2); }
    rect(8, 36, 112, 12, lw); for (i = 0; i < 9; i++) hl(M.round(56 + i * 1.6), 36 + i, 5 + i, pt);
    for (x = 14; x < 118; x += 4) if (x < 54 || x > 62) rect(x, 32, 2, 5, T('#fff6ea')); hl(12, 34, 42, T('#fff6ea')); hl(64, 34, 52, T('#fff6ea'));
    /* the garden tree */
    var s1 = M.sin(k.sw * 0.7) * (0.8 + k.wf * 1.8 + 1.5 * k.stm) - 2 * k.stm, tk = T('#8c6480'), ca = T('#e87c9c'), cb = mix(T('#ffbcc8'), wh, sn * 0.9); rect(38, 26, 4, 14, tk);
    [[40, 17, 7], [33, 22, 6], [47, 22, 6], [40, 25, 6]].forEach(function (b) { disc(M.round(b[0] + s1), b[1], b[2], ca); }); [[38, 14, 4], [31, 20, 3], [46, 19, 3]].forEach(function (b) { disc(M.round(b[0] + s1), b[1], b[2], cb); });
    e = evIn(c, 'rabbit'); if (e) { var hop = M.abs(M.sin(e.tt * 2.2)), go = e.p < 0.4 ? e.p / 0.4 * 0.5 : e.p < 0.62 ? 0.5 : 0.5 + (e.p - 0.62) / 0.38 * 0.5, mv = e.p < 0.4 || e.p > 0.62; x = M.round(go <= 0.5 ? lerp(42, 57, go * 2) : lerp(57, 42, go * 2 - 1)); y = 34 - M.round(mv ? hop * 3 : 0); sprite(['....w.w.', '....g.g.', '....ggg.', '.gggggeg', 'gggggggg', 'wgggggg.', '..gg.gg.'], { g: T('#fff0ec'), w: T('#f8a8b8'), e: '#3a2a50' }, x, y, go > 0.5, env(e.p, 0.06, 0.94)); } evEnd();
    if (k.sno < 0.9) { var pu = c.st.pet || (c.st.pet = { u: 0 }); pu.u += k.dt * (0.1 + k.wf * 0.3); for (i = 0; i < 10; i++) { var lu = (pu.u + i * 0.1 + hsh(i) * 0.06) % 1; rect(M.round(32 + hsh(i * 3) * 18 + lu * (22 + k.wf * 40) + M.sin(lu * 12 + i) * 2), M.round(18 + hsh(i * 5) * 6 + lu * 18), 2, M.sin(lu * 18 + i) > 0 ? 2 : 1, T('#ffc4d4'), env(lu, 0.1, 0.85) * (1 - k.sno)); } }
    wetMir(k, 39, 6, 0.4, 13, 114); rings(k, 14, 84, 38, 43, 8);
    hazeOver(k, 18, 42, 0.7); beyond(c, k, 8, 4, 120, 46, 40); glass(c, k, 14, 7, 113, 42, 38);
    if (sn > 0.05) for (x = 12; x < 116; x++) { var sh = M.round(sn * (3 + M.sin(x * 0.13))); vl(x, 44 - sh, sh, wh); }
    e = evIn(c, 'bird'); if (e) { var ba = env(e.p, 0.05, 0.95), fly = 1 - smooth01(e.p, 0, 0.14) + smooth01(e.p, 0.86, 1), hp = fly < 0.05 && M.sin(e.tt * 1.7) > 0.6 ? 1 : 0, bx = M.round(69 - fly * 10), by = M.round(28 - fly * 18 - hp), bl = T('#4a94dc'); disc(bx, by, 3, bl); rect(bx - 3, by, 4, 3, T('#ffe08a')); disc(bx - 2, by - 4, 2, bl); rect(bx - 4, by - 4, 2, 1, '#ffffff'); px(bx - 3, by - 5, '#2a2850'); hl(bx - 6, by - 4, 2, T('#f0a040')); hl(bx + 3, by + 1, 4, scl(bl, 0.8)); if (fly > 0.05) rect(bx, by - (M.sin(e.tt * 9) > 0 ? 6 : 0), 3, 5, scl(bl, 0.85)); else { px(bx - 1, by + 4, T('#c07050')); px(bx + 1, by + 4, T('#c07050')); } } evEnd();
    blit(layer('kitchen', function () {
      rect(0, 0, W, H, '#f4dca4'); for (y = 7; y < 50; y += 8) hl(0, y, W, '#e8cc98'); for (x = 6; x < W; x += 8) vl(x, 0, 50, '#e8cc98');
      /* one wide sash and one narrow casement */
      rect(9, 2, 110, 43, '#fff6e6'); rect(13, 6, 71, 38, '#e4d0c0'); rect(88, 6, 27, 38, '#e4d0c0'); for (y = 7; y < 44; y++) for (x = 14; x < 114; x++) if (x < 83 || x > 88) hole(x, y);
      rect(6, 44, 116, 3, '#fff6e6'); hl(6, 47, 116, '#d8b8ac');
      /* counter and butler sink */
      rect(0, 51, W, 3, '#f0b088'); rect(0, 54, W, 10, '#d8806c'); hl(0, 54, W, '#b86860'); rect(56, 50, 36, 11, '#fffaf0'); rect(56, 50, 36, 2, '#ffffff'); hl(56, 61, 36, '#d4c4c8'); vl(91, 51, 10, '#e0d0d0');
      /* swan-neck tap */
      rect(78, 37, 3, 14, '#e8b450'); rect(68, 35, 11, 3, '#e8b450'); hl(70, 34, 8, '#ffe49a'); rect(67, 36, 3, 6, '#e8b450'); vl(67, 37, 5, '#ffe49a'); vl(78, 39, 11, '#ffe49a'); rect(76, 48, 7, 3, '#c88c48'); rect(82, 43, 5, 2, '#e8b450');
      /* herb pots */
      [[19, 0], [32, 1], [50, 2]].forEach(function (p, n) { rect(p[0] - 5, 38, 11, 3, '#f09468'); rect(p[0] - 4, 41, 9, 5, '#d8705a'); vl(p[0] + 4, 41, 5, '#b85a54'); });
      /* pan rail */
      rect(66, 2, 38, 2, '#7a88b0');
    }, function (x, y) { return clamp(M.max(fall(76, 6, 76)(x, y), fall(100, 44, 40)(x, y) * 0.8) + 0.15, 0, 1); }), k.R);
    /* herbs, swaying a touch */
    var G = function (h) { return k.R(C(h), 0.75); }, sw = M.sin(k.sw * 0.6) * (0.05 + k.wf * 0.12), g1 = G('#2f9c70'), g2 = G('#7cd088');
    disc(19, 34, 4, g1); disc(15, 35, 3, g1); disc(23, 35, 3, g1); disc(18 + M.round(sw * 6), 31, 3, g1); rect(18 + M.round(sw * 6), 30, 3, 2, g2); rect(14, 34, 3, 2, g2); rect(22, 34, 3, 2, g2);
    for (i = -2; i <= 2; i++) tline(32 + i, 37, 32 + i * 2 + sw * 14, 26 + M.abs(i) * 2, 1, i % 2 ? g2 : g1); rect(M.round(31 + sw * 14), 24, 3, 3, G('#d08ce0')); rect(M.round(36 + sw * 14), 28, 2, 2, G('#d08ce0'));
    leaf(50, 38, -1.57 + sw, 13, 2.4, 0, g2); leaf(49, 38, -2.3 + sw, 11, 2.2, 0.3, g1); leaf(51, 38, -0.85 + sw, 11, 2.2, -0.3, g1);
    /* gingham half-curtain on its brass rod across the narrow casement */
    rect(86, 21, 31, 1, k.R(C('#e8b450'), 0.7)); var GT = [], gc = ['#fff4ec', '#f49aa0', '#e4566a'];
    for (j = 0; j < 3; j++) { GT.push(k.R(C(gc[j]), 0.7)); GT.push(scl(GT[j * 2], 0.88)); }
    /* it fills like a sail, folds running across, and settles again */
    var gu = 0.5 + 0.5 * M.sin(t * 0.75), bz = (0.35 + 0.65 * gu) * (1 + k.wf + 0.8 * k.stm); for (i = 0; i < 28; i++) { var ui = i / 27, lift = bz * (1.2 + 4.6 * M.sin(ui * PI * 0.85 + 0.5) * gu + 0.9 * M.sin(i * 0.5 - t * 2)), by2 = M.round(45 - lift); for (y = 22; y < by2; y++) { var u = (y - 22) / 22, sx2 = -bz * u * u * (3.6 + 1.6 * M.sin(t * 1.5 - u * 2.4)) , fd = M.sin(i * 0.42 - t * 1.3) > 0.5 ? 1 : 0, cv = M.floor((y - 22) * 23 / (by2 - 22)); x = i + 88 + M.round(sx2); px(x, y, y === by2 - 1 ? GT[3] : GT[(((i >> 2) % 2) + ((cv >> 2) % 2)) * 2 + fd]); } }
    /* kettle stands in front of the curtain */
    blit(layer('kettle', function () {
      for (i = 0; i < 11; i++) { x = M.round(8.4 * M.sqrt(M.max(0, 1 - M.pow((i - 7) / 8.6, 2)))); hl(108 - x, 40 + i, x * 2 + 1, i > 8 ? '#2c6c94' : '#3c9cc0'); } rect(103, 43, 2, 5, '#a0e0f0'); hl(104, 39, 9, '#2c6c94'); rect(107, 37, 3, 2, '#ffd070'); arc(108, 39, 7, PI, TAU, '#5a5078', 1, 2); tline(100, 48, 95, 42, 3, '#3c9cc0'); rect(93, 40, 4, 2, '#2c6c94');
    }, fall(100, 34, 50)), k.R);
    steam(k, 88, 39, 32, 0.75, -0.3);
    /* copper pans on the rail */
    [[76, 7, 6, 0], [95, 5, 4, 1.3]].forEach(function (p) { var sp = M.sin(t * 1.7 + p[3]) * (0.35 + 3 * k.stm), Rr = function (h) { return k.R(C(h), 0.9); }, X = M.round(p[0] + sp), Y = 4 + p[1] + p[2] - 1; tline(p[0], 4, X, Y - p[2] + 1, 2, Rr('#a85c50')); disc(X, Y, p[2], Rr('#e8845c')); disc(X - 1, Y - 1, p[2] - 2, Rr('#ffb084')); if (p[2] > 5) disc(X, Y, 2, Rr('#f09870')); });
  } });

/* 8 treehouse ------------------------------------------------------------- */
W3.add({ id: 'treehouse', name: 'Treehouse', how: 'A lantern and rope ladder swing in the plank opening above misty treetops; leaves toss in wind, drip in rain and carry snow',
  ev: [{ id: 'squirrel', mean: 600, dur: 12, ok: function (q) { return !q.night; } }, { id: 'geese', mean: 700, dur: 22 }, { id: 'owl', mean: 700, dur: 20, night: true, ok: function (q) { return q.night; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, sn = clamp(k.sa * 1.6, 0, 1), wh = T('#f4f8ff');
    skyFill(k, 0, 36, 7); wStars(k, 0, 30, 46, 33); orb(k, [54, 23], [50, 27], [54, 22], 5); wClouds(k, 4, k.cloudy ? 3 : 1);
    /* canopy ridges falling away into mist */
    [['#a8d0d0', 30, 3, 0.09, 0.5, 4], ['#6cbca8', 36, 3, 0.13, 0.22, 5], ['#3c9c8c', 43, 3, 0.17, 0.05, 6]].forEach(function (r, n) {
      var col = mix(T(r[0]), k.sky[2], r[4]), hi = mix(mix(col, '#ffffff', 0.14), '#ffc080', k.duskF * 0.2), ox = M.sin(k.sw * 0.7 + n) * k.wf * (n * 0.8);
      for (i = -1; i < 128 / (r[5] * 1.7) + 1; i++) { x = M.round(i * r[5] * 1.7 + ox); y = M.round(r[1] + r[2] * M.sin(i * 1.3 + n * 2)); disc(x, y, r[5], col); disc(x - 1, y - 2, r[5] - 2, sn > 0.15 ? mix(hi, wh, sn * 0.8) : hi); }
      rect(0, r[1] + 3, W, 12, col);
      hl(0, r[1] + 4, W, mix(col, '#ffffff', 0.15), 0.5); hl(0, r[1] + 5, W, mix(col, '#ffffff', 0.2), 0.5);
    });
    e = evIn(c, 'geese'); if (e) for (i = 0; i < 7; i++) { var gx = lerp(24, 116, e.p) - M.abs(i - 3) * 7, gy = 12 - e.p * 3 + (i - 3) * 2.4; ebird(M.round(gx), M.round(gy), M.sin(e.tt * 4 + i) > 0, T('#5a5a90'), env(e.p, 0.08, 0.92)); } evEnd();
    hazeOver(k, 24, 48, 0.7);
    /* rope ladder outside */
    var lw = M.sin(k.sw * 0.6) * (0.9 + k.wf * 3 + 2 * k.stm) - 2 * k.stm, LT = function (h) { return mix(T(h), h, 0.55 * k.lit * (1 - k.d)); }, rc = LT('#f0d8a8'); for (y = 2; y < 54; y++) { var lo = M.round(lw * (y / 54)); rect(91 + lo, y, 1, 1, rc); rect(100 + lo, y, 1, 1, rc); if (y % 7 > 4) rect(90 + lo, y, 12, 1, LT(y % 7 === 5 ? '#e09068' : '#b46858')); }
    beyond(c, k, 20, 2, 112, 52, k.rain ? 56 : 42);
    /* branch through the opening and a bird */
    var bc2 = LT('#9a6078'); tline(16, 45, 52, 42, 4, bc2); tline(52, 42, 86, 37, 3, bc2); tline(68, 40, 78, 45, 2, bc2); if (sn > 0.1) { tline(24, 42, 52, 39, 1 + M.round(sn), wh); tline(52, 40, 86, 35, 1 + M.round(sn * 0.6), wh); }
    var bh = M.sin(t * 0.37) > 0.55 ? 1 : 0, bt = M.sin(t * 0.23) > 0.2; if (!k.storm) { var B1 = 57, BY = 38; if (k.d > 0.12 || !evOf(c, 'owl')) { var bb = LT('#4a9cdc'), bs = LT('#ff9a60'); disc(B1, BY - 3, 3, bb); hl(B1 - 2, BY - 1, 5, bs); rect(B1 - 1, BY - 2, 4, 2, bs); disc(B1 + (bt ? 2 : -2), BY - 7 + bh, 2, bb); px(B1 + (bt ? 3 : -3), BY - 7 + bh, '#ffffff'); rect(B1 + (bt ? 5 : -6), BY - 7 + bh, 2, 1, T('#ffd060')); line(B1 - (bt ? 3 : -3), BY - 2, B1 - (bt ? 7 : -7), BY + 1, scl(bb, 0.8)); line(B1 - (bt ? 3 : -3), BY - 3, B1 - (bt ? 7 : -7), BY, bb); } }
    e = evOf(c, 'squirrel'); if (e) { x = M.round(e.p < 0.45 ? lerp(22, 45, smooth01(e.p, 0, 0.4)) : lerp(45, 22, smooth01(e.p, 0.65, 1))); y = M.round(41 - (x - 24) * 0.09); var rt = e.p < 0.5, mv = e.p < 0.4 || e.p > 0.65; sprite(mv && M.floor(e.tt * 5) % 2 ? ['.tt.......', 'tttt..oo..', 'ttt.ooooo.', '.tooooooo.', '..ooooo...', '.o....o...'] : ['ttt...o...', 'tttt..ooo.', '.ttt.oooo.', '.ttoooow..', '..oooooo..', '...o.o....'], { o: T('#e87a4c'), t: T('#ffa870'), w: '#ffffff' }, x - 5, y - 8, !rt, env(e.p, 0.06, 0.94)); }
    e = evOf(c, 'owl'); if (e) { var oa = env(e.p, 0.15, 0.85), bl = M.sin(e.tt * 1.1) > 0.93; disc(44, 36, 4, '#8a80c8', oa); disc(44, 32, 4, '#a89ce0', oa); px(41, 27, '#a89ce0', oa); px(47, 27, '#a89ce0', oa); if (!bl) { rect(41, 31, 3, 2, '#ffe070', oa); rect(45, 31, 3, 2, '#ffe070', oa); px(42, 32, '#2a2050', oa); px(46, 32, '#2a2050', oa); } px(44, 33, '#ffa050', oa); }
    glow(k, 80, 26, 30, 0.2);
    var OP = [[31, 7], [70, 3], [104, 6], [113, 27], [106, 50], [66, 54], [27, 50], [18, 28]];
    blit(layer('tree', function () {
      for (x = 0; x < W; x++) { var b = x % 13, bn = (x / 13) | 0; for (y = 0; y < H; y++) px(x, y, b < 1 ? '#a0585c' : (bn % 2 ? '#c87c70' : '#d08878')); }
      for (i = 0; i < 9; i++) { x = 5 + i * 13; if (x > 18 && x < 112) { rect(x, 1, 2, 1, '#8a5060'); } }
      /* rim, then opening */ for (i = 0; i < OP.length; i++) { var q = OP[(i + 1) % OP.length]; tline(OP[i][0], OP[i][1], q[0], q[1], 5, '#f0b890'); } poly(OP, hole);
      rect(0, 54, W, 10, '#b46a6c'); hl(0, 54, W, '#f0b890'); hl(0, 59, W, '#a45e66');
      /* books and a mug on the ledge, right of caption */ rect(68, 51, 13, 3, '#e8a848'); rect(70, 48, 11, 3, '#4c9ca8'); rect(97, 49, 6, 5, '#f8f0e0'); rect(103, 50, 2, 3, '#d8c8c8'); hl(97, 51, 6, '#e86a5a');
    }, function (x, y) { return clamp(fall(74, 24, 68)(x, y) + 0.1, 0, 1); }), k.R);
    /* big leaves crowding the frame */
    var sw = M.sin(k.sw * 0.8) * (0.03 + k.wf * 0.2), G = function (h, l) { return k.R(C(h), l); }, G1 = G('#1f8878', 0.55), G2 = G('#34a47c', 0.6), G3 = G('#5cc084', 0.7), R1 = G('#78d8a0', 0.7), R2 = G('#a8eca4', 0.8);
    leaf(130, 14, 2.7 + sw, 24, 6, 0.3, G1, R1); leaf(131, 30, 2.95 - sw, 25, 6, -0.4, G2, R2); leaf(128, 48, 3.4 + sw, 22, 5, -0.5, G3, R2);
    leaf(-3, 24, 0.35 + sw, 25, 6, 0.4, G2, G('#58b890', 0.5)); leaf(-4, 42, -0.1 - sw, 28, 6, 0.35, G1, G('#48a488', 0.5)); leaf(84, -4, 0.9 + sw, 17, 4, 0.5, G3, R2);
    if (sn > 0.2) { leaf(129, 28, 2.95 - sw, 17, 2, -0.4, wh); leaf(0, 40, -0.1 - sw, 18, 2, 0.35, wh); }
    /* drip from leaf tips */
    if (k.wet > 0.1) for (i = 0; i < 3; i++) { var dp = (t * 0.55 + i * 0.37) % 1; x = [107, 26, 95][i]; y = [38, 40, 9][i]; if (dp < 0.4) rect(x, y, 2, 2, '#e8faff', k.wet * dp * 2.2); else if (y + (dp - 0.4) * (dp - 0.4) * 130 < 50) rect(x, M.round(y + (dp - 0.4) * (dp - 0.4) * 130), 1, 3, '#e8faff', k.wet * 0.9); }
    /* lantern */
    var la = M.sin(k.sw * 0.9) * (0.09 + k.wf * 0.28 + 0.12 * k.stm), LX = 74 + M.sin(la) * 17, LY = 4 + M.cos(la) * 13; line(74, 3, LX, LY - 4, G('#f0d8a8', 0.7)); x = M.round(LX); y = M.round(LY); hl(x - 2, y - 4, 5, G('#3c7c90', 0.6)); hl(x - 3, y - 3, 7, G('#3c7c90', 0.6)); rect(x - 3, y - 2, 7, 8, mix(G('#fff0c8', 0.6), '#ffcc58', k.lit)); rect(x - 1, y, 3, 4, mix(G('#ffe0a0', 0.6), '#fff4c0', k.lit)); hl(x - 4, y + 6, 9, G('#3c7c90', 0.6)); vl(x - 3, y - 2, 8, G('#3c7c90', 0.6)); vl(x + 3, y - 2, 8, G('#3c7c90', 0.6)); glow(k, x, y + 2, 16, 0.5);
  } });

/* 9 lamp room ------------------------------------------------------------- */
/* Octagonal lantern seen from its own axis: centre x 83, front facet 57-109, side facets run to x 8 and off the right edge. */
W3.add({ id: 'lamproom', name: 'Lamp Room', how: 'The great Fresnel lens turns on its geared table, bull\'s-eye panels passing across the front; beams sweep the sea by dusk and night, swell rolls in, rain and storm lash the panes',
  ev: [{ id: 'ship', mean: 600, dur: 38, night: true, ok: function (q) { return !q.storm; } }, { id: 'whale', mean: 900, dur: 14, ok: function (q) { return !q.night && !q.storm; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, HY = 28, LX = 83, LY = 29, st = c.st.lmp || (c.st.lmp = { a: 0.5, w: 0, b: 0 });
    st.a += k.dt * 0.32; st.w += k.dt * (1 + k.wf * 2); st.b += k.dt * (1.4 + k.wf);
    skyFill(k, 12, HY, 5); wStars(k, 14, 27, 40, 17); orb(k, [47, 20], [40, 25], [46, 20], 4); wClouds(k, 9, 1, 19);
    var nr = mix(T('#3494b8'), '#3c5878', 0.35 * k.ra + 0.2 * k.stm), hz = mix(k.sky[2], nr, 0.5); for (y = HY; y < 50; y += 2) rect(0, y, W, 2, mix(hz, nr, M.pow((y - HY) / 22, 0.6)));
    /* swell: long crests rolling toward us, taller and white-capped in wind */
    var cr = mix(nr, '#ffffff', 0.34 + 0.2 * k.stm), tr = scl(nr, 0.84), amp = 0.8 + 2.4 * k.stm + k.wf;
    for (i = 0; i < 5; i++) { var ph = (st.w * 0.05 + i / 5) % 1, yy = HY + 2 + ph * ph * 22, fa = M.min(1, ph * 5) * M.min(1, (1 - ph) * 5), ht = ph * amp; for (x = 0; x < W; x++) { var wv = M.sin(x * (0.16 - ph * 0.08) + i * 2.3 + st.w * 0.25) + 0.5 * M.sin(x * 0.07 - st.w * 0.2 + i), yq = M.round(yy - wv * ht); vl(x, yq, 1 + (ph > 0.5 ? 1 : 0), cr, fa * (wv > -0.2 ? 0.85 : 0.35)); vl(x, yq + 1 + (ph > 0.5 ? 1 : 0), 1 + M.round(ph * 2), tr, fa * 0.6); if (k.wf > 0.4 && wv > 1) vl(x, yq - 1, 2, '#ffffff', fa * k.wf); } }
    var gx = k.sunA > 0.5 ? lerp(40, 47, clamp((k.el - 0.12) / 0.6, 0, 1)) : 46, ga = 0.7 * k.su; if (ga > 0.02) for (y = HY + 1; y < 46; y += 2) { var gw = 3 + (y - HY) * 0.25; hl(M.round(gx - gw / 2 + M.sin(t * 0.9 + y) * 1.4), y, M.round(gw), k.sunA > 0.5 ? '#ffe6a8' : '#dce6ff', ga * (1 - (y - HY) / 24)); }
    rings(k, 40, 126, 32, 46, 8, 0.5);
    /* coast far below: green headland, pale beach, surf, three cottages */
    var hd = mix(T('#6cb890'), T('#eef4ff'), clamp(k.sa * 1.6, 0, 1)), sd = T('#f0d4a4'), sf = 1 + M.round(k.stm * 2);
    for (x = 0; x < 44; x++) { y = M.round(31 + x * x * 0.0085 + M.sin(x * 0.3) * 0.7); if (y > 47) break; var bh = M.max(2, M.round(8 - x * 0.14)), su = M.sin(st.b * 0.6 + x * 0.22) * (0.8 + k.stm * 2); vl(x, y, bh, hd); vl(x, y + bh, 2, sd); vl(x, y + bh + 2 + M.round(su), sf, '#ffffff', 0.8); }
    [[11, 30], [18, 32], [25, 34]].forEach(function (h) { rect(h[0], h[1], 4, 3, T('#fff0e0')); hl(h[0] - 1, h[1] - 1, 6, T('#e0685c')); if (k.lit > 0.05) rect(h[0] + 1, h[1] + 1, 2, 1, '#ffd070', k.lit); });
    /* a sailing boat always out there, in harbour when it storms */
    x = M.round(((st.b * 1.5 + 14) % 104) + 28); if (x < 126) { var bb = M.round(M.sin(st.b * 0.7) * 0.7), sa2 = 1 - k.stm; hl(x - 2, 38 + bb, 7, T('#c84c5c'), sa2); hl(x - 1, 39 + bb, 5, T('#a03c58'), sa2); for (i = 0; i < 6; i++) hl(x + 1, 32 + i + bb, 1 + (i >> 1), T('#ffffff'), sa2); for (i = 0; i < 5; i++) hl(x - 1 - (i >> 1), 33 + i + bb, 1 + (i >> 1), T('#ffe0b8'), sa2); }
    var SC = function (h) { return mix(T(h), h, 0.6 * k.lit * (1 - k.d)); };
    e = evIn(c, 'ship'); if (e) { x = M.round(lerp(22, 104, e.p)); var a = env(e.p, 0.1, 0.9); hl(x - 8, 30, 18, SC('#4c5c9c'), a); hl(x - 7, 31, 15, SC('#e8504c'), a); rect(x - 6, 28, 13, 2, SC('#ffffff'), a); hl(x - 4, 27, 8, SC('#ffffff'), a); rect(x - 2, 24, 2, 3, SC('#e8504c'), a); rect(x + 2, 24, 2, 3, SC('#e8504c'), a); if (k.lit > 0.3) for (i = 0; i < 4; i++) px(x - 5 + i * 3, 29, '#ffb840', a); hl(x - 11, 32, 24, '#ffffff', a * 0.35); } evEnd();
    e = evIn(c, 'whale'); if (e) { var wa = env(e.p, 0.1, 0.9), wc = T('#3c5488'), su2 = M.sin(e.p * PI); x = 47; y = 44; for (i = -6; i <= 6; i++) { var hh = M.round(su2 * 4 * M.sqrt(1 - i * i / 40)); vl(x + i, y - hh, hh, wc, wa); } hl(x - 9, y, 19, '#ffffff', wa * 0.6); if (e.p > 0.3 && e.p < 0.7) { i = M.sin((e.p - 0.3) / 0.4 * PI) * 6; vl(x - 2, y - 4 - i, i, '#ffffff', 0.8); hl(x - 4, y - 5 - i, 5, '#ffffff', 0.7); } } evEnd();
    hazeOver(k, 18, 40, 0.7); beyond(c, k, 0, 12, 128, 50, 40);
    /* one beam per bull's-eye, foreshortened as it swings to and from us */
    var ba = k.lit * clamp(1 - k.d * 1.35, 0, 1); if (ba > 0.02) for (var n = 0; n < 4; n++) { var dx = M.sin(st.a + n * PI / 2), fc = M.abs(M.cos(st.a + n * PI / 2)), ln = M.abs(dx) * 104, dr = dx > 0 ? 1 : -1, bi = ba * M.pow(M.abs(dx), 1.5); for (x = 12; x < ln; x++) { var X = LX + dr * x; if (X < 0 || X > 127) break; var w = 2 + x * (0.09 + 0.1 * fc), al = bi * (1 - x / (ln + 1)), cy = LY - x * 0.05; for (y = M.ceil(cy - w); y <= cy + w; y++) px(X, y, '#fff0b0', al * M.min(1, (w - M.abs(y - cy)) / (w * 0.6))); } }
    glass(c, k, 4, 16, 126, 45, 30);
    if (k.sa > 0.05) for (x = 0; x < W; x++) { var sh = M.round(k.sa * (3 + M.sin(x * 0.15))); vl(x, 48 - sh, sh, T('#f4f8ff')); }
    blit(layer('lamp2', function () {
      /* cone roof: ribs run from every corner of the ring to one boss above the lens */
      rect(0, 0, W, 12, '#a89ce0'); poly([[8, 12], [LX, 0], [57, 12]], '#988cd4'); poly([[109, 12], [LX, 0], [158, 12]], '#988cd4'); [8, 57, 109, 158, -26, 192].forEach(function (b) { line(b, 11, LX, 0, '#c0b4ec'); });
      rect(0, 12, W, 2, '#f6ece0'); hl(0, 14, W, '#c8b4b4');
      /* glazing bars at the octagon corners, sill, dado */
      [8, 57, 109].forEach(function (b) { rect(b - 1, 14, 3, 34, '#f6ece0'); vl(b + 1, 15, 33, '#c8b4b4'); });
      rect(0, 48, W, 3, '#f6ece0'); hl(0, 50, W, '#c8b4b4'); rect(0, 51, W, 13, '#bc6064'); rect(57, 51, 52, 13, '#d87a70'); rect(0, 51, 8, 13, '#ac545e'); [8, 57, 109].forEach(function (b) { vl(b, 51, 13, '#b45c60'); });
      /* brass bearing above, column and plinth below */
      rect(LX - 2, 0, 5, 9, '#d8a048'); rect(LX - 4, 0, 9, 2, '#e8b450'); rect(LX - 5, 52, 11, 8, '#d8a048'); rect(LX - 4, 52, 2, 8, '#f4cc70'); rect(LX + 3, 52, 3, 8, '#b07848'); rect(LX - 9, 60, 19, 4, '#d8a048'); hl(LX - 9, 60, 19, '#f4cc70');
    }, fall(LX, 30, 74)), k.R);
    /* Fresnel lens: a straight glass drum of four panels, each a bull's-eye with arched prisms stepping above and below */
    var lit = k.lit * (1 - k.d * 0.3), g1 = mix(mix('#b4ecec', '#7c9cd4', k.nightF), '#ffe9a0', lit * 0.9), g2 = mix(mix('#3c98b0', '#34549c', k.nightF), '#d87838', lit * 0.9), g0 = mix(mix('#7ccad4', '#587cbc', k.nightF), '#ffc060', lit * 0.9), br = k.R(C('#d8a048'), 1), bh2 = k.R(C('#ffdc88'), 1), bd = k.R(C('#a06c40'), 0.9), R = 12, tab = [], HP = PI / 2;
    for (i = 0; i < 4; i++) { var gz = M.pow(M.max(0, M.cos(st.a + i * HP - (k.sunA > 0.5 ? -0.6 : 0.5))), 10) * (0.55 * k.su + 0.1) * (1 - lit * 0.5) + lit * 0.4 * M.pow(M.max(0, M.cos(st.a + i * HP)), 8); tab.push([mix(g1, '#ffffff', gz), mix(g0, '#ffffff', gz * 0.8), mix(g2, '#ffffff', gz * 0.45)]); }
    for (x = -R; x <= R; x++) {
      var ph2 = M.asin(clamp(x / (R + 0.5), -1, 1)), q = (ph2 - st.a + 4000 * TAU + PI / 4) / HP, pn = M.floor(q), lu = (q - pn - 0.5) * HP, u = lu * 8.6, tb = tab[((-pn) % 4 + 4) % 4], mul = M.abs(lu) > HP / 2 - 0.09, sd2 = M.abs(x) > R - 2;
      for (y = 12; y < 47; y++) {
        var v = y - LY, av = M.abs(v), ed = av > 15 ? 3 : av > 13 ? 1 : 0; if (M.abs(x) > R - ed) continue; var rr = M.sqrt(u * u + v * v), cc;
        if (mul) cc = br; else if (rr < 7.2) cc = rr < 2 ? '#ffffff' : rr < 3.2 ? tb[0] : rr < 4.3 ? tb[2] : rr < 5.9 ? tb[0] : tb[2];
        else { var bv = av + M.abs(u) * 0.55; cc = tb[(M.floor(bv) % 4) < 1 ? 2 : (M.floor(bv) % 4) < 3 ? 0 : 1]; }
        if (sd2 && !mul) cc = scl(cc, 0.8); px(LX + x, y, cc);
      }
    }
    /* bulb burning on the axis */
    if (lit > 0.03) { disc(LX, LY, 3, '#fff4c0', 0.75 * lit); halo(LX, LY, 21, '#ffb850', lit * 0.2); } else { rect(LX - 1, LY - 2, 3, 4, '#ffffff', 0.7); } rect(LX - 1, LY - 1, 3, 3, '#ffffff', 0.6 + 0.4 * lit);
    /* brass hoops and the geared turntable */
    rect(LX - 8, 9, 17, 3, br); hl(LX - 8, 9, 17, bh2); hl(LX - R, 22, R * 2 + 1, br, 0.0); rect(LX - R - 1, 14, 1, 31, bd); rect(LX + R + 1, 14, 1, 31, bd);
    rect(LX - 13, 47, 27, 2, bh2); rect(LX - 14, 49, 29, 3, bd); for (x = -14; x <= 14; x++) if (M.sin(M.asin(x / 14.5) * 14 - st.a * 14) > 0) vl(LX + x, 49, 3, br);
  } });

/* 10 library bay ---------------------------------------------------------- */
W3.add({ id: 'librarybay', name: 'Library Bay', how: 'The cat sleeps, wakes, stretches, turns round and settles while autumn leaves stream past the bay; rain runs on three panes, storm thrashes the trees and the reading lamp comes on',
  ev: [{ id: 'geese', mean: 600, dur: 18, night: true, ok: function (q) { return !q.storm; } }, { id: 'robin', mean: 700, dur: 16, ok: function (q) { return !q.night && !q.storm; } }],
  draw: function (c, o) {
    var k = begin(c, o), T = k.T, t = k.t, i, x, y, e, sn = clamp(k.sa * 1.6, 0, 1), wh = T('#f4f8ff');
    skyFill(k, 0, 38, 6); wStars(k, 2, 26, 44, 51); orb(k, [66, 12], [64, 29], [66, 13], 4); wClouds(k, 3, k.cloudy ? 3 : 1);
    rect(0, 36, W, 12, mix(T('#8cc498'), wh, sn)); for (i = 0; i < 9; i++) disc(22 + i * 11, 36, 4, mix(mix(T('#88b8b0'), k.sky[2], 0.3), wh, sn * 0.5));
    /* two trees with loose crowns */
    var s1 = M.sin(k.sw * 0.7) * (0.7 + k.wf * 1.8 + 2 * k.stm) - 3 * k.stm;
    [[36, 44, '#f0a058', '#ffc878', 1], [92, 44, '#e87860', '#ffa874', 1.1], [54, 42, '#e8b860', '#ffdc8c', 0.65]].forEach(function (r, n) {
      var X = r[0], z = r[4], tk = T('#8a6484'), c1 = scl(T(r[2]), 1 - 0.3 * k.nightF), c2 = scl(T(r[3]), 1 - 0.3 * k.nightF), ox = M.round(s1 * z); rect(X - 1, 24, z > 0.8 ? 3 : 2, 20, tk); tline(X, 32, X + 6 * z, 26, 1, tk);
      [[0, -26, 8], [-7, -21, 6], [7, -20, 6], [0, -17, 6]].forEach(function (b) { disc(M.round(X + b[0] * z + ox), M.round(r[1] + b[1] * z), M.round(b[2] * z), c1); }); [[-2, -29, 5], [-8, -23, 3], [6, -22, 3]].forEach(function (b) { disc(M.round(X + b[0] * z + ox), M.round(r[1] + b[1] * z), M.round(b[2] * z), sn > 0.15 ? mix(c2, wh, sn) : c2); });
    });
    e = evIn(c, 'geese'); if (e) for (i = 0; i < 7; i++) { var gx = lerp(24, 116, e.p) - M.abs(i - 3) * 7, gy = 12 - e.p * 3 + (i - 3) * 2.4; ebird(M.round(gx), M.round(gy), M.sin(e.tt * 4 + i) > 0, T('#5a5a90'), env(e.p, 0.08, 0.92)); } evEnd();
    var st = c.st.lib || (c.st.lib = { u: 0 }); st.u += k.dt * (0.13 + k.wf * 0.24); var ln = 16; for (i = 0; i < ln; i++) { var lu = (st.u * (0.8 + 0.4 * hsh(i * 7)) + i / ln) % 1; rect(M.round(14 + hsh(i) * 58 + lu * (30 + k.wf * 60) + M.sin(lu * 13 + i) * 2.5), M.round(8 + hsh(i * 3) * 18 + lu * (14 + hsh(i * 5) * 12)), 2, M.sin(lu * 20 + i) > 0 ? 2 : 1, T(i % 2 ? '#ffc060' : '#f06848'), env(lu, 0.1, 0.9) * (1 - 0.8 * k.sno)); }
    hazeOver(k, 18, 44, 0.7); beyond(c, k, 24, 2, 106, 46, 36); glass(c, k, 26, 6, 103, 42, 36);
    e = evIn(c, 'robin'); if (e) { var ra = env(e.p, 0.08, 0.92), ry = M.round(15 - 14 * (1 - smooth01(e.p, 0, 0.15)) - 16 * smooth01(e.p, 0.86, 1)), hp = M.sin(e.tt * 1.7) > 0.7 ? 1 : 0; x = 78; disc(x, ry - hp, 3, T('#9a7484'), ra); rect(x + 1, ry - 1 - hp, 3, 3, T('#ff7048'), ra); disc(x + 2, ry - 4 - hp, 2, T('#9a7484'), ra); px(x + 3, ry - 4 - hp, '#ffffff', ra); px(x + 5, ry - 4 - hp, '#ffc040', ra); rect(x - 6, ry, 4, 1, T('#7a5a74'), ra); vl(x + 1, ry + 3, 2, T('#c88060'), ra); } evEnd();
    if (sn > 0.05) for (x = 25; x < 104; x++) { y = x < 43 ? 47 - (x - 25) * 0.17 : x > 86 ? 44 + (x - 86) * 0.17 : 44; var h4 = M.round(sn * (3 + M.sin(x * 0.3))); vl(x, M.round(y) - h4, h4 + 1, wh); }
    blit(layer('lib', function () {
      rect(0, 0, W, H, '#e8c8b0');
      var CL2 = ['#c86a68', '#5c98a4', '#d89a58', '#8878b0', '#64a48c', '#d88890'], r = rng(77);
      function shelves(x0, w, mute) { rect(x0, 0, w, 54, '#a8606c'); for (var row = 0; row < 5; row++) { var ry = -1 + row * 11, X = x0 + 2; rect(x0 + 1, ry + 1, w - 2, 9, '#8c5068'); while (X < x0 + w - 3) { var bw = 2 + M.floor(r() * 3), bh = 6 + M.floor(r() * 3), bc = CL2[M.floor(r() * 6)]; bw = M.min(bw, x0 + w - 2 - X); if (ry < 16 && mute) bc = mix(bc, '#8c5068', 0.45); if (r() < 0.1) { X += 2; continue; } rect(X, ry + 10 - bh, bw, bh, bc); if (bw > 2 && row > 1) hl(X, ry + 12 - bh, bw, '#ffe0a8'); X += bw; } hl(x0, ry + 10, w, '#d08878'); } }
      shelves(0, 22, 1); shelves(107, 21, 1);
      /* bay: two angled sides and a wide centre */
      function pane(p, m) { poly(p, '#fff4e4'); poly(m, hole); }
      pane([[23, 0], [44, 3], [44, 47], [23, 51]], [[26, 3], [42, 5.5], [42, 44], [26, 47]]); pane([[43, 3], [87, 3], [87, 47], [43, 47]], [[45, 5], [85, 5], [85, 44], [45, 44]]); pane([[86, 3], [107, 0], [107, 51], [86, 47]], [[88, 5.5], [104, 3], [104, 47], [88, 44]]);
      rect(45, 20, 40, 2, '#fff4e4'); tline(26, 20, 41, 21, 2, '#fff4e4'); tline(88, 21, 104, 20, 2, '#fff4e4'); vl(43, 3, 44, '#d0a8a0'); vl(87, 3, 44, '#d0a8a0');
      /* seat */
      rect(22, 47, 85, 6, '#58a0a8'); hl(22, 47, 85, '#7cc4c0'); rect(22, 53, 85, 11, '#e0a890'); hl(22, 53, 85, '#b87878'); rect(0, 54, 22, 10, '#a8606c'); rect(107, 54, 21, 10, '#a8606c'); for (i = 0; i < 2; i++) rect(56 + i * 26, 56, 20, 6, '#d09880');
      /* cushions */ poly([[28, 36], [38, 38], [37, 48], [27, 47]], '#f0b058'); poly([[37, 38], [47, 37], [49, 47], [38, 48]], '#e87078'); rect(41, 41, 3, 3, '#ffc0a8');
      /* lamp stand */ rect(98, 14, 2, 36, '#e8b450'); rect(95, 49, 8, 2, '#e8b450'); hl(90, 13, 9, '#e8b450');
    }, function (x, y) { return clamp(M.max(fall(88, 28, 62)(x, y), 0.22), 0, 1); }), k.R);
    /* lamp shade */
    for (i = 0; i < 6; i++) hl(88 - i, 14 + i, 5 + i * 2, mix(k.R(C(i > 4 ? '#7cc4c0' : '#3c8ca4'), 0.8), i > 3 ? '#fff0b0' : '#ffb85c', k.lit)); glow(k, 90, 21, 17, 0.4);
    if (k.lit > 0.05) for (y = 20; y < 47; y++) { var cw = 5 + (y - 20) * 0.42; hl(M.round(90 - cw), y, M.round(cw * 2), '#ffc870', 0.13 * k.lit * (1 - k.d * 0.6)); }
    /* the cat: sleeps, lifts its head, stretches, stands, turns right round and settles the other way */
    var cy = st.ct = (st.ct === undefined ? 5 : st.ct) + k.dt, CP = 27, cn = M.floor(cy / CP), cp = cy - cn * CP, dir = cn % 2 ? 1 : -1, K = function (h) { return k.R(C(h), 0.85); }, o1 = K('#f09448'), o2 = K('#ffc47c'), o3 = K('#d8703c'), oi = K('#8a4450'), CXX = 71, B = 48;
    var S = function (a, b) { return smooth01(cp, a, b); }, wake = S(8, 9) , up = S(12, 13.2) * (1 - S(22, 23.2)), str = S(10.2, 11.4) * (1 - S(13.4, 14.4)), turn = S(15.5, 20.5), wd = M.cos(turn * PI), af = M.abs(wd), dr = wd >= 0 ? dir : -dir, br = M.sin(t * 1.35) > 0 ? 1 : 0, slp = (1 - wake) + S(24.4, 25.4);
    var bw = M.round(lerp(10, 5 + 5 * af, up)), bx = CXX, lift = M.round(up * 6);
    if (up > 0.15) { /* on its feet */
      for (i = 0; i < 4; i++) { var lx = M.round(bx + [-0.8, -0.35, 0.4, 0.85][i] * bw * (dr > 0 ? 1 : -1)), wl = turn > 0 && turn < 1 ? M.round(M.sin(cp * 5 + i * 2)) : 0, ff = i > 1 ? M.round(str * 4 * dr) : 0; tline(lx, B - lift - 1, lx + ff + wl, B, 2, i % 2 ? o3 : o1); }
    }
    for (x = -bw; x <= bw; x++) { var fr = x / bw * dr, sl = str * (up * 4) * fr, th = lerp((8 + (slp > 0.5 ? br : 0)), 7, up) * M.sqrt(M.max(0, 1 - x * x / (bw * bw + 6))), y1 = M.round(B - lift + sl * 0.7), hh = M.round(th); vl(bx + x, y1 - hh, hh + (up > 0.15 ? 1 : 0), o1); if ((x + 20) % 4 === 0 && M.abs(x) < bw - 1) vl(bx + x, y1 - hh, 3, o3); if (up < 0.15) vl(bx + x, y1 - 1, 1, o2); }
    /* tail: curled while asleep, a slow question mark when up */
    if (up > 0.15) { var tx0 = bx - dr * bw, ty0 = B - lift - 5 - M.round(str * 3); for (i = 0; i < 9; i++) rect(M.round(tx0 - dr * M.min(3, i * 0.7) + dr * M.max(0, i - 6) + M.sin(t * 1.6 + i * 0.4) * i * 0.16), ty0 - i, 2, 1, i > 6 ? o2 : o3); }
    else { var tf = M.round(M.sin(t * 0.9) > 0.6 ? 1 : 0); tline(bx - dr * 10, 46, bx - dr * 3, 48, 2, o3); rect(bx - dr * 1 - 1, 47 - tf, 3, 2, o2); }
    /* head */
    var hx = M.round(bx + dr * lerp(9, 4 + 7 * af, up)), hy = M.round(43 - wake * 4 * (1 - S(24.4, 25.4)) - up * 5 + str * 7), away = up > 0.5 && af < 0.35 && turn > 0.5;
    rect(hx - 4, hy - 2, 9, 6, o1); hl(hx - 3, hy - 3, 7, o1); rect(hx - 4, hy - 5, 2, 3, o1); rect(hx + 3, hy - 5, 2, 3, o1); px(hx, hy - 3, o3); px(hx, hy - 2, o3);
    hl(hx - 2, hy + 2, 5, o2); px(hx, hy + 1, K('#e86a78')); if (slp < 0.4 && str < 0.6 && M.sin(t * 1.1) < 0.94) { rect(hx - 3, hy - 1, 2, 2, '#9cf0a0'); rect(hx + 2, hy - 1, 2, 2, '#9cf0a0'); px(hx - 2, hy, '#2a2040'); px(hx + 2, hy, '#2a2040'); } else { hl(hx - 3, hy, 2, oi); hl(hx + 2, hy, 2, oi); }
  } });
