if (W3.strip === undefined) W3.strip = false; /* true: skip cloud sheets, rain, flakes and lightning */
/* Papercut: layered paper lightboxes. Shapes are stamped as material ids into a depth-tested buffer,
   then one pass adds inner glow, cut-edge rims, drop shadows and snow caps. */
var m_abs = Math.abs, m_ceil = Math.ceil, m_cos = Math.cos, m_exp = Math.exp, m_floor = Math.floor, m_max = Math.max, m_min = Math.min, m_pow = Math.pow, m_random = Math.random, m_round = Math.round, m_sin = Math.sin, m_sqrt = Math.sqrt; /* cached: global lookups are slow in the per-pixel loops */
var ST = 136, PO = 4 * ST + 4, LV = 32, B = null, DD = null, CUR = null;
function pI(x, y) { return y * ST + x + PO; }
function zs(x, y, m) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = y * ST + x + PO; if (DD[m] >= DD[B[i]]) B[i] = m; }
function zr(x, y, w, h, m) { x = m_round(x); y = m_round(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) zs(x + i, y + j, m); }
function ze(cx, cy, rx, ry, m) { for (var y = m_floor(cy - ry); y <= cy + ry + 1; y++) for (var x = m_floor(cx - rx); x <= cx + rx + 1; x++) { var a = (x - cx) / (rx + 0.3), b = (y - cy) / (ry + 0.3); if (a * a + b * b <= 1) zs(x, y, m); } }
function zp(p, m) {
  var lo = 99, hi = -99, i, n = p.length, y, xs, a, b, x;
  for (i = 0; i < n; i++) { lo = m_min(lo, p[i][1]); hi = m_max(hi, p[i][1]); }
  for (y = m_max(0, m_floor(lo)); y <= m_min(63, m_ceil(hi)); y++) {
    xs = []; for (i = 0; i < n; i++) { a = p[i]; b = p[(i + 1) % n]; if ((a[1] <= y + 0.5) !== (b[1] <= y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) / (b[1] - a[1]) * (b[0] - a[0])); }
    xs.sort(function (u, v) { return u - v; });
    for (i = 0; i + 1 < xs.length; i += 2) for (x = m_ceil(xs[i] - 0.5); x < xs[i + 1] - 0.5 + 0.001; x++) zs(x, y, m);
  }
}
function zl(x0, y0, x1, y1, m, th) { th = th || 1; var n = m_max(1, m_ceil(m_max(m_abs(x1 - x0), m_abs(y1 - y0)))), o = (th - 1) / 2; for (var i = 0; i <= n; i++) { var x = m_round(x0 + (x1 - x0) * i / n - o), y = m_round(y0 + (y1 - y0) * i / n - o); if (th === 1) zs(x, y, m); else zr(x, y, th, th, m); } }
function zh(f, m, yb) { for (var x = 0; x < W; x++) for (var y = m_max(0, m_round(f(x))); y < (yb || H); y++) zs(x, y, m); }
function zsp(rows, pal, x, y, flip) { x = m_round(x); y = m_round(y); for (var j = 0; j < rows.length; j++) for (var r = rows[j], n = r.length, i = 0; i < n; i++) { var ch = r.charAt(flip ? n - 1 - i : i); if (ch !== '.' && pal[ch] !== undefined) zs(x + i, y + j, pal[ch]); } }
function gs(x, c, w) { return m_exp(-m_pow((x - c) / w, 2)); }
/* masked post pixels: only on material m / only behind depth d */
function pm(x, y, m, col, a) { x = m_floor(x); y = m_floor(y); if (x >= 0 && y >= 0 && x < W && y < H && B[pI(x, y)] === m) px(x, y, col, a); }
function pd(x, y, d, col, a) { x = m_floor(x); y = m_floor(y); if (x >= 0 && y >= 0 && x < W && y < H && DD[B[pI(x, y)]] < d) ep(x, y, col, a); }
function pdsp(rows, pal, x, y, flip, a, d) { x = m_round(x); y = m_round(y); for (var j = 0; j < rows.length; j++) for (var r = rows[j], n = r.length, i = 0; i < n; i++) { var ch = r.charAt(flip ? n - 1 - i : i); if (ch !== '.' && pal[ch] && x + i < 95) pd(x + i, y + j, d, pal[ch], a); } }
function m3(a, w) { var x = labOf(a[0]), y = labOf(a[1]), z = labOf(a[2]), q = w[0], r = w[1], s = w[2]; return fromLab([x[0] * q + y[0] * r + z[0] * s, x[1] * q + y[1] * r + z[1] * s, x[2] * q + y[2] * r + z[2] * s]); }
function n3(a, w) { return a[0] * w[0] + a[1] * w[1] + a[2] * w[2]; }

/* weather sheets added to every outdoor world: three rows of puffy cloud, a bolt, two hanging storm banks, umbrellas */
var CKC = [['#dde3ec', '#e6bab4', '#5a66a4'], ['#bcc7da', '#c896a8', '#6a76b4'], ['#99a8c6', '#a2789c', '#525e9c'], ['#7f8dae', '#7e5e8a', '#262e5e'], ['#8f9dbc', '#906c94', '#2e3668']];
function addBank(def) {
  var d = def.cd || 0.9, u = def.ud || 5.1, m = def.mats, t = def.wc || '#93a0b8', q;
  if (!def.noBank) { for (q = 0; q < 5; q++) m['ck' + (q + 1)] = [d + [0, 0.02, 0.04, 0.07, 0.06][q], mix(CKC[q][0], t, 0.16), mix(CKC[q][1], t, 0.1), mix(CKC[q][2], def.nb || def.wn || '#39447a', 0.4), { g: 0.22, bank: 1 }]; m.blt = [d + 0.065, '#fff6c0', '#fff0b0', '#fff2b4', { e: 1, blt: 1 }]; }
  m.um1 = [u, '#ffb42e', '#ffb038', '#f8a838', { g: 0 }]; m.um2 = [u, '#2fb0b8', '#38a0b0', '#389cae', { g: 0 }]; m.um3 = [u, '#f0607c', '#d84c70', '#cc4c74', { g: 0 }]; m.pp = [u, '#6c4474', '#563060', '#6a4c88', { g: 0, ns: 1 }];
}
function cloudEdge(seed, r0, r1) { /* periodic puff profile, 0 at the seams and up to r1 high */
  var a = new Float32Array(192), r = rng(seed), x = 0, i, d; while (x < 192) { var R = r0 + r() * (r1 - r0), c = x + R * 0.7; for (i = -m_ceil(R); i <= R; i++) { d = m_sqrt(m_max(0, R * R - i * i)) * 0.85; var X = ((m_round(c + i) % 192) + 192) % 192; if (d > a[X]) a[X] = d; } x += R * 1.62; } return a;
}
var CE = [cloudEdge(3, 13, 19), cloudEdge(8, 11, 18), cloudEdge(21, 10, 16), cloudEdge(34, 7, 11), cloudEdge(55, 7, 12)];
function bankRow(e, off, base, dir, m) { /* dir 1: puffs up, filled below; -1: hanging from the top */
  var x, y, h, i, d = DD[m]; for (x = 0; x < W; x++) { h = CE[e][((m_floor(x - off) % 192) + 192) % 192]; if (dir > 0) for (y = m_max(0, m_round(base - h)); y < 56; y++) { i = pI(x, y); if (d >= DD[B[i]]) B[i] = m; } else for (y = m_min(55, m_round(base + h)); y >= 0; y--) { i = pI(x, y); if (d >= DD[B[i]]) B[i] = m; } }
}
function bank(k, S, M, def) {
  var bk = def.bk || [13, 23, 33], up = (1 - S.cl) * 50, i; if (S.cl < 0.01) return;
  for (i = 0; i < 3; i++) bankRow(i, S.cx * [0.55, 1, 1.6][i] + i * 70, bk[i] + 5 + i + up * (0.7 + i * 0.3), 1, M['ck' + (i + 1)]);
  if (S.wr > 0.01) { bankRow(3, S.cx * 1.9 + 20, (def.hg || 2) - 24 * (1 - S.wr) + 4 * S.st, -1, M.ck4); if (S.st > 0.01) bankRow(4, S.cx * 1.3 + 90, (def.hg || 2) + 9 - 34 * (1 - S.st), -1, M.ck5); }
  if (S.bo > 0.1) bolt(S.bp[0], S.bp[1] + 3 - 40 * (1 - smooth01(S.bo, 0.05, 0.7)), M.blt, 1);
}
function bolt(x, y, m, z) { zp([[x + 2, y], [x + 9, y], [x + 5, y + 11], [x + 10, y + 11], [x - 3, y + 31], [x + 1, y + 17], [x - 4, y + 17]], m); }
function umbr(x, y, um, pp, tilt, st) { /* stroller, y = feet */
  x = m_round(x); y = m_round(y); tilt = tilt || 0; zr(x - 1, y - 5, 3, 4, pp); zr(x - 1 + (st ? 1 : 0), y - 1, 1, 1, pp); zr(x + 1 - (st ? 1 : 0), y - 1, 1, 1, pp); zr(x + tilt, y - 8, 1, 3, pp);
  zr(x - 1 + tilt, y - 12, 3, 1, um); zr(x - 3 + tilt, y - 11, 7, 1, um); zr(x - 4 + tilt, y - 10, 9, 2, um); zr(x - 4 + tilt, y - 8, 1, 1, um); zr(x + 4 + tilt, y - 8, 1, 1, um);
}
function strollers(k, S, M, L) { /* [x0, speed, y or fn, colour]; they pop up with the rain and stay home in a storm */
  var p = clamp(S.wr * (1 - S.sn) * (1 - 1.6 * S.st) * 1.3, 0, 1); if (p < 0.03) return;
  L.forEach(function (w) { var x = ((w[0] + S.T * w[1]) % 150 + 150) % 150 - 11, y = typeof w[2] === 'function' ? w[2](x) : w[2]; umbr(x, y + (1 - p) * 15, M['um' + w[3]], M.pp, w[1] > 0 ? 1 : -1, m_sin(S.T * 5 + w[0]) > 0); });
}

/* scene worlds (def.pal, def.gl): every weather has its own palette and light, blended by the eased weights S.W */
var WXN = ['clear', 'cloudy', 'rain', 'snow', 'storm', 'windy', 'partly', 'fog', 'downpour', 'hail', 'sleet', 'lightning'];
function wxi(k, S) { var p = S.page ? WXN.indexOf(S.page) : -1; return p >= 0 ? p : k.storm ? 4 : k.rain ? 2 : k.snow ? 3 : S.wy ? 5 : k.cloudy ? 1 : 0; }
var PLAB = {}, PKEY = -1; /* Lab values of the twelve palettes at the present hour */
function palOf(pal, nm, q, w, w3) { var i, l, s = 0, a = 0, b = 0, c = 0, one, e, K = w3[0] + w3[1] * 7 + w3[2] * 53; if (K !== PKEY) { PKEY = K; PLAB = {}; } e = PLAB[nm] || (PLAB[nm] = []); for (i = 0; i < 12; i++) { if (w[i] < 0.004) continue; if (w[i] > 0.996) return m3(i && pal[WXN[i]][nm] || [q[1], q[2], q[3]], w3); one = e[i] || (e[i] = labOf(m3(i && pal[WXN[i]][nm] || [q[1], q[2], q[3]], w3))); a += one[0] * w[i]; b += one[1] * w[i]; c += one[2] * w[i]; s += w[i]; } return fromLab([a / s, b / s, c / s]); }
function glowOf(gl, w, w3) { var o = { x: 0, y: 0, r: 0, c: null, s: [0, 0, 0] }, i, j, g, s = 0; for (i = 0; i < 12; i++) { if (w[i] < 0.004) continue; g = gl[WXN[i]]; s += w[i]; o.x += n3(g.x, w3) * w[i]; o.y += n3(g.y, w3) * w[i]; o.r += g.r * w[i]; for (j = 0; j < 3; j++) o.s[j] += g.s[j] * w[i]; o.c = o.c ? o.c.map(function (c, j) { return mix(c, g.c[j], w[i] / s); }) : g.c; } o.x /= s; o.y /= s; o.r /= s; for (j = 0; j < 3; j++) o.s[j] /= s; return o; }

function world(def) {
  addBank(def);
  var names = Object.keys(def.mats), n = names.length, M = {}, D = new Float32Array(256), DN = new Float32Array(256), mx = 0, i;
  for (i = 0; i < n; i++) { var q = def.mats[names[i]]; M[names[i]] = i; D[i] = q[0]; DN[i] = q[4] && q[4].e ? NaN : q[0]; mx = m_max(mx, q[0]); }
  var LUT = new Float32Array(n * LV * 3), RIM = new Float32Array(n * 3), SNO = new Float32Array(n * 3), EM = new Uint8Array(n), NS = new Uint8Array(n), NC = new Uint8Array(n);
  for (i = 0; i < n; i++) { var f = def.mats[names[i]][4] || {}; EM[i] = f.e ? 1 : 0; NS[i] = f.ns || f.e ? 1 : 0; }
  var GM = new Uint8Array(W * H), gkey = '', pkey = ['', '', '', ''], pkS = null, pkH = 0;
  function frame(c, o) {
    var k = wk(c, o); if (def.pal && o.page) { x0 = o.page; k.storm = x0 === 'storm'; k.snow = x0 === 'snow'; k.rain = x0 === 'rain' || x0 === 'storm' || x0 === 'downpour' || x0 === 'hail' || x0 === 'sleet'; }
    var x0, S = c.st.pc, dt = k.dt, x, y, i, j;
    DD = D;
    if (!S) { S = c.st.pc = { base: new Uint8Array(ST * 72), buf: new Uint8Array(ST * 72), la: k.lights ? 1 : 0, cl: k.cloudy ? 1 : 0, st: k.storm ? 1 : 0, wr: k.rain ? 1 : 0, sn: k.snow ? 1 : 0, T: 0, dr: rR(0, 60), cx: rR(0, 190), wv: 0, hz: k.haze, bo: 0, bt: 0, bg: 14, bi: 0, bp: (def.bolts || [[44, 14]])[0], sp: [], rf: 0, fk: [] }; B = S.base; S.k0 = k; S.W = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]; S.page = o.page; S.wy = o.wind >= 18; S.wi = wxi(k, S); S.W[S.wi] = 1; S.W1 = S.W.slice(); S.e2 = S.e3 = k.el; def.build(M); if (def.init) def.init(S, M); }
    var e1 = 1 - m_exp(-dt * (def.pal ? 0.4 : 1.2));
    S.T += dt; S.dr += dt * (0.8 + k.wf * 9); S.wv += dt * (1.6 + k.wf * 5);
    S.cx += dt * (2.6 + k.wf * 9); S.la += ((k.lights || k.rain ? 1 : 0) - S.la) * e1; S.wr += ((k.rain ? 1 : 0) - S.wr) * e1; S.sn += ((k.snow ? 1 : 0) - S.sn) * e1; S.cl += ((k.cloudy ? 1 : 0) - S.cl) * e1; S.st += ((k.storm ? 1 : 0) - S.st) * e1; S.hz += (k.haze - S.hz) * e1;
    if (def.pal) { x0 = 1 - m_exp(-dt * 0.42); S.e3 += (k.el - S.e3) * x0; S.e2 += (S.e3 - S.e2) * x0; k.el = S.e2; }
    var wd = clamp((k.el - 0.12) / 0.6, 0, 1), wn = clamp((0.12 - k.el) / 0.5, 0, 1), w3 = [wd, 1 - wd - wn, wn];
    /* the paper bolt swells and fades, never flashes, then moves elsewhere */
    S.bt += dt; if (S.bt > S.bg) { S.bt = 0; S.bg = rR(12, 20); S.bi++; S.bp = (def.bolts || [[44, 14], [90, 12]])[S.bi % (def.bolts || [0, 0]).length]; } S.bo = S.st * smooth01(S.bt, 0.4, 1.6) * (1 - smooth01(S.bt, 2.4, 4.2));
    var ew = 1 - m_exp(-dt * 0.55), wi; S.page = o.page; if (o.wind >= 20) S.wy = true; else if (o.wind < 16) S.wy = false; wi = S.wi = wxi(k, S); for (i = 0; i < 12; i++) { S.W1[i] += ((i === wi ? 1 : 0) - S.W1[i]) * ew; S.W[i] += (S.W1[i] - S.W[i]) * ew; } /* two stages: eases in and out over about 10 s, and can turn back at any moment */
    k.w3 = w3; S.k = k; S.M = M; k.la = S.la;
    /* materials */
    var G = def.gl ? glowOf(def.gl, S.W, w3) : def.glow, gc = m3(G.c, w3), gsr = n3(G.s, w3), vg = n3(G.v || [0.94, 0.8, 0.62], w3), back = m3(def.mats[names[0]].slice(1, 4), w3);
    var cl = S.cl, wr = S.wr, st = S.st, sno = S.sn, wash = mix(mix(mix('#a6b3cc', def.wo || def.wc || '#93a0b8', def.wm || 0.22), '#5c698f', 0.4 * wr + 0.4 * st), '#e2e8f4', sno * 0.45), nt = clamp(wn + w3[1] * 0.35, 0, 1);
    if (def.wk) wash = mix(wash, def.wo, def.wk * (1 - sno * 0.6));
    wash = mix(wash, mix(def.wn || '#39447a', '#1e2650', 0.3 * wr + 0.2 * st), nt); S.fz = (S.fz || 0) + (k.fl - (S.fz || 0)) * (1 - m_exp(-dt * 2.6)); var fl = S.fz * 0.42;
    /* scene palettes rarely change: rebuild the table only when a weight moves */
    var pk = def.pal ? S.W.concat(w3, S.hz, S.la, S.wr, S.lm || 0).map(function (v) { return m_round(v * 500); }).join() : ''; var pa = !def.pal || pkS !== S, ph = pa ? 0 : pkH = (pkH + 1) % 4; if (pa || pk !== pkey[ph]) for (pa ? pkey = [pk, pk, pk, pk] : pkey[ph] = pk, pkS = S, i = ph; i < n; i += pa ? 1 : 4) { /* a quarter of the papers each frame */
      var q = def.mats[names[i]], op = q[4] || {}, col = m3([q[1], q[2], q[3]], w3), dd = 1 - q[0] / mx, resp = op.g === undefined ? 0.1 + 0.9 * dd * dd : op.g;
      if (def.pal) col = palOf(def.pal, names[i], q, S.W, w3); if (op.lm) col = mix(col, m3(op.lm, w3), S.lm);
      if (op.off) col = mix(m3(op.off, w3), col, S.la);
      if (op.bank) { col = mix(col, '#eef2fa', sno * (0.42 - 0.27 * wn)); col = mix(scl(col, 1 - 0.13 * wr - 0.17 * st), wash, 0.12); }
      else if (op.blt) col = mix('#a8a4d8', col, m_min(1, S.bo * 1.3));
      else if (!op.e && !def.pal) { col = mix(col, wash, m_min(0.85, cl * ((0.34 + 0.13 * wr + 0.09 * st) * ((def.wf || 0.28) + (1.1 - (def.wf || 0.28)) * dd) * (op.g === 0 ? 0.3 : 1) + (i ? 0 : 0.3)))); col = scl(col, 1 - (0.05 * cl + 0.09 * wr + 0.12 * st) * (op.g === 0 ? 0.45 : 1)); }
      col = mix(col, back, op.e ? 0 : S.hz * 0.55 * (i ? 0.35 + 0.65 * dd : 0));
      if (fl > 0.004 && !def.pal) col = mix(col, '#eef0ff', fl * (0.15 + 0.85 * dd));
      var g1 = gsr * resp * (def.pal ? (i ? 1 - 0.75 * w3[1] - 0.45 * w3[2] : 1) : 1 - 0.72 * cl - 0.1 * st);
      for (j = 0; j < LV; j++) { var u = j / (LV - 1), v = op.e || op.ns ? 1 : vg + (1 - vg) * m_min(1, u * 1.6), a = g1 * u * u * (3 - 2 * u), p = (i * LV + j) * 3; for (x = 0; x < 3; x++) LUT[p + x] = col[x] * v * (1 - a) + gc[x] * a; }
      var rm = n3([0.42, 0.36, 0.22], w3) * (1 - 0.3 * wr), sn = mix('#ffffff', col, 0.12 + 0.42 * wn);
      for (x = 0; x < 3; x++) { RIM[i * 3 + x] = (x === 0 ? 255 : gc[x] * 0.5 + 127) * rm; SNO[i * 3 + x] = sn[x]; }
      if (op.nr) RIM[i * 3] = -1; if (op.nc) NC[i] = 1;
    }
    var gx = typeof G.x === 'number' ? G.x : n3(G.x, w3), gy = typeof G.y === 'number' ? G.y : n3(G.y, w3), key = m_round(gx * 4) + ',' + m_round(gy * 4) + ',' + m_round(G.r);
    if (key !== gkey) { gkey = key; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = (x - gx) / G.r; j = (y - gy) / (G.r * (G.sq || 0.8)); GM[y * W + x] = m_max(0, m_round((1 - m_sqrt(i * i + j * j)) * (LV - 1))); } }
    /* stamp */
    B = S.buf; B.set(S.base); if (!def.noBank) bank(k, S, M, def); if (def.dyn) def.dyn(k, S, M, c);
    for (y = 0; y < H; y++) { i = pI(0, y); B[i - 1] = B[i - 2] = B[i - 3] = B[i]; i = pI(127, y); B[i + 1] = B[i + 2] = B[i + 3] = B[i]; }
    for (j = 1; j < 4; j++) { B.copyWithin(pI(-3, -j), pI(-3, 0), pI(131, 0)); B.copyWithin(pI(-3, 63 + j), pI(-3, 63), pI(131, 63)); }
    /* composite */
    var ss = n3(def.pal ? [0.8, 0.3, 0.7] : [0.8, 0.95, 1.1], w3), ez = 0, eg, s0b, rk = 1; if (def.pal && w3[0] < 0.999) { for (i = 0; i < 12; i++) ez += S.W[i] * (EDGE[i][0] * w3[1] + EDGE[i][1] * w3[2]); rk = w3[0]; } var tr = def.sh || [1, 1, 1], s0 = tr[0] * ss, s1 = tr[1] * ss, s2 = tr[2] * ss, sa = k.sa, Z = B, m, d, s, p, r, g, b, u1, l1;
    for (y = 0, o = 0; y < H; y++) for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) {
      m = Z[i]; d = D[m]; p = (m * LV + GM[y * W + x]) * 3; r = LUT[p]; g = LUT[p + 1]; b = LUT[p + 2];
      if (!EM[m]) {
        u1 = DN[Z[i - ST]]; l1 = DN[Z[i - 1]];
        if (!NS[m]) {
          s = 0;
          if (u1 > d) s = 0.3; else if (DN[Z[i + ST]] > d) s = 0.26; else if (l1 > d) s = 0.26; else if (DN[Z[i + 1]] > d) s = 0.16;
          else if (DN[Z[i - 2 * ST]] > d) s = 0.19; else if (DN[Z[i + 2 * ST]] > d) s = 0.16; else if (DN[Z[i - 2]] > d) s = 0.15;
          else if (DN[Z[i - 3 * ST]] > d) s = 0.09; else if (DN[Z[i + 3 * ST]] > d) s = 0.08; else if (DN[Z[i - 3]] > d) s = 0.06;
          if (s) { r *= 1 - s * s0; g *= 1 - s * s1; b *= 1 - s * s2; }
        }
        if (ez > 0.02 && !NS[m] && d > 0.85 && RIM[m * 3] >= 0) { /* light from behind burns along every cut edge that faces it */
          s = d - 0.4; if (u1 < s || (x < gx ? DN[Z[i + 1]] : l1) < s) { eg = ez * (0.16 + 1.0 * GM[y * W + x] / (LV - 1)) * (u1 < s ? 1 : 0.8); if (eg > 0.9) eg = 0.9; r += (gc[0] - r) * eg; g += (gc[1] - g) * eg; b += (gc[2] - b) * eg; }
        }
        s = m * 3;
        if (RIM[s] >= 0) {
          if (u1 < d) {
            if (sa > 0.05 && !NS[m] && !NC[m]) { r += (SNO[s] - r) * sa; g += (SNO[s + 1] - g) * sa; b += (SNO[s + 2] - b) * sa; }
            else { r += rk * RIM[s] * (1 - r / 255); g += rk * RIM[s + 1] * (1 - g / 255); b += rk * RIM[s + 2] * (1 - b / 255); }
          } else if (l1 < d) { s0b = 0.5 * rk; r += RIM[s] * s0b * (1 - r / 255); g += RIM[s + 1] * s0b * (1 - g / 255); b += RIM[s + 2] * s0b * (1 - b / 255); }
          else if (sa > 0.4 && !NS[m] && !NC[m] && DN[Z[i - 2 * ST]] < d) { p = (sa - 0.4) * 1.1; r += (SNO[s] - r) * p; g += (SNO[s + 1] - g) * p; b += (SNO[s + 2] - b) * p; }
          else if (sa > 0.7 && !NS[m] && !NC[m] && d > 3 && DN[Z[i - 3 * ST]] < d) { p = 0.5; r += (SNO[s] - r) * p; g += (SNO[s + 1] - g) * p; b += (SNO[s + 2] - b) * p; }
        }
      }
      fb[o] = r; fb[o + 1] = g; fb[o + 2] = b;
    }
    if (!def.noBank && S.bo > 0.05) { warm(S.bp[0] + 3, S.bp[1] + 17, 26, 0.24 * S.bo, '#c8c0ff'); }
    if (def.post) def.post(k, S, M, c);
    if (!def.ownWx) { splashes(k, S, M, def); rainStrips(k, S, wn, mx); flakes(k, S, mx); }
  }
  W3.add({ id: def.id, name: def.name, how: def.how, softDim: !!def.softDim, ev: def.ev, draw: frame });
}
/* cut-paper rain: staggered ranks of slanted strips, each with its own thin shadow so it shows on light and dark paper */
function rainStrips(k, S, wn, mx) {
  if (S.wr < 0.03) return; var st = S.st, sl = 0.12 + k.wf * 0.62, dx = 7.2, i, j, l, x, y, u, L, near;
  S.rf += k.dt * (46 + 20 * st);
  for (l = 0; l < 2; l++) { near = l === 1; L = near ? 5 : 4; var P = near ? 23 : 17, sp = near ? 1 : 0.72, dl = near ? 99 : mx * 0.62, a = S.wr * (near ? 0.8 : 0.5), hi = wn > 0.5 ? (near ? '#cfe0ff' : '#8ea6dc') : (near ? '#ffffff' : '#eaf2ff'), sh = C(wn > 0.5 ? '#141c44' : '#3c5688'); hi = C(hi);
    for (i = -8; i < 26; i++) for (j = 0; j < 5; j++) { u = (S.rf * sp + j * P + hsh(i * 3.7 + l * 9) * P * 0.4 + i * 6.1) % (P * 5); y = u - 8; if (y > 66) continue; x = i * dx + l * 3 + y * sl; if (y < 9 && near) continue;
      for (var q = 0; q < L; q++) { pd2(x - sl * q + 1, y - q, dl, sh, a * 0.38); pd2(x - sl * q, y - q, dl, hi, a * (q === L - 1 ? 0.6 : 1)); } } }
}
/* paper snow: small discs, some behind the scenery */
function flakes(k, S, mx) {
  if (S.sn < 0.03) return; var n = 74, i, q; while (S.fk.length < n) S.fk.push({ x: rR(-10, 138), y: rR(-6, 66), d: rU(), ph: rR(0, 6) });
  for (i = 0; i < n; i++) { q = S.fk[i]; q.y += (5 + q.d * 6) * k.dt; q.x += k.wf * 14 * k.dt; if (q.y > 66) { q.y = -3; q.x = rR(-14, 134); } if (q.x > 134) q.x -= 146;
    var x = q.x + m_sin(S.T * 0.9 + q.ph) * 2.4, dl = q.d > 0.45 ? 99 : mx * 0.6, a = S.sn; pd2(x, q.y, dl, '#ffffff', a); if (q.d > 0.45) { pd2(x + 1, q.y, dl, '#ffffff', a); pd2(x, q.y + 1, dl, '#f2f6ff', a); pd2(x + 1, q.y + 1, dl, '#d4def0', a); } }
}
/* def.spl: [x0, x1, y0, y1, water?] areas that ring or splash */
function splashes(k, S, M, def) {
  var L = def.spl, i, q, a, r; if (!L || S.wr < 0.03) { S.sp.length = 0; return; } S.sa2 = (S.sa2 || 0) + k.dt * (15 + 9 * S.st) * S.wr;
  while (S.sa2 > 1) { S.sa2--; q = L[m_floor(rU() * L.length * 0.999)]; S.sp.push({ x: rR(q[0], q[1]), y: rR(q[2], q[3]), w: q[4], a: 0 }); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q.a += k.dt; if (q.a > 0.85) { S.sp.splice(i, 1); continue; } a = 1 - q.a / 0.85;
    if (q.w) { r = 1 + q.a * 6; for (var t = 0; t < 14; t++) pm(q.x + m_cos(t * TAU / 14) * r, q.y + m_sin(t * TAU / 14) * r * 0.38, M.water, '#ffffff', a * 0.85); }
    else { r = m_round(q.a * 4); pd2(q.x - 1 - r, q.y - 2 + (r > 1 ? 1 : 0), 99, '#ffffff', a * 0.9); pd2(q.x + 1 + r, q.y - 2 + (r > 1 ? 1 : 0), 99, '#ffffff', a * 0.9); pd2(q.x, q.y - 1, 99, '#e6f0ff', a * 0.8); } }
}
function pd2(x, y, d, col, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x >= W || y >= H || DD[B[y * ST + x + PO]] >= d) return; if (typeof col === 'string') col = C(col); if (a > 1) a = 1; var i = (y * W + x) * 3; fb[i] += (col[0] - fb[i]) * a; fb[i + 1] += (col[1] - fb[i + 1]) * a; fb[i + 2] += (col[2] - fb[i + 2]) * a; }
/* paper clouds on threads: lower into view when it gets cloudy */
function clouds(k, S, m, L) {
  for (var i = 0; i < m_min(2, L.length); i++) {
    var c = L[i], sp = 190, z = c[2], x = ((c[0] + S.dr * (c[3] || 0.5)) % sp) - 30, y = c[1]; x = m_round(x); y = m_round(y);
    ze(x, y, 4 * z, 3 * z, m); ze(x + 5 * z, y - 1.6 * z, 4.4 * z, 4 * z, m); ze(x + 10 * z, y + 0.2 * z, 4 * z, 2.8 * z, m); zr(x - 5 * z, y + z, m_round(20 * z), m_round(2.2 * z), m);
  }
}
/* pinhole stars, on the back sheet only */
function pins(k, S, m, n, seed, y1, col) {
  var a = clamp((0.08 - k.el) * 3, 0, 1) * (1 - S.cl), r = rng(seed), i; if (a < 0.03) return;
  for (i = 0; i < n; i++) { var x = m_floor(r() * W), y = m_floor(r() * y1), b = r(); if (inZone(x, y) && b < 0.6) continue; pm(x, y, m, col || '#fff0d0', a * (0.45 + 0.5 * b) * (0.75 + 0.25 * m_sin(S.T * 0.7 + b * 40))); }
}
/* slow horizontal glints on water */
function glim(S, M, x, y0, y1, col, a, wd) { for (var y = y0; y < y1; y += 2) { var w = wd * (0.6 + 0.4 * m_sin(y * 1.7 + S.wv * 0.5)), xo = m_sin(y * 1.1 + S.wv * 0.7) * 1.6; for (var i = 0; i < w; i++) pm(x - w / 2 + xo + i, y, M, col, a * (1 - (y - y0) / (y1 - y0 + 4))); } }
function warm(cx, cy, r, a, col) { /* additive glow, written straight to the framebuffer */
  if (a < 0.02) return; cx = m_round(cx); cy = m_round(cy); col = C(col || '#ff9a3c'); var y0 = m_max(0, cy - r), y1 = m_min(63, cy + r), x0 = m_max(0, cx - r), x1 = m_min(127, cx + r), R = col[0] * a, G = col[1] * a, Q = col[2] * a, x, y, i, d, r2 = r * r;
  for (y = y0; y <= y1; y++) for (x = x0, i = (y * W + x) * 3; x <= x1; x++, i += 3) { d = (x - cx) * (x - cx) + (y - cy) * (y - cy); if (d >= r2) continue; d = 1 - m_sqrt(d) / r; fb[i] = m_min(255, fb[i] + R * d); fb[i + 1] = m_min(255, fb[i + 1] + G * d); fb[i + 2] = m_min(255, fb[i + 2] + Q * d); }
}
function bird(x, y, up, col, a, d) { var s = up ? -1 : 1; pd(x - 3, y + s, d, col, a); pd(x - 2, y + (up ? -1 : 0), d, col, a); pd(x - 1, y, d, col, a); pd(x, y, d, col, a); pd(x + 1, y, d, col, a); pd(x + 2, y + (up ? -1 : 0), d, col, a); pd(x + 3, y + s, d, col, a); }
function burst(e, cx, cy, R, cols) {
  var p = e.q2, r = R * (1 - m_pow(1 - p, 2.4)), a = 0.9 * m_min(1, p * 8) * (1 - smooth01(p, 0.45, 1)), i, j;
  for (j = 0; j < 3; j++) for (i = 0; i < 8 + j * 4; i++) { var an = i / (8 + j * 4) * TAU + j * 0.3, rr = r * (0.36 + j * 0.32), x = cx + m_cos(an) * rr, y = cy + m_sin(an) * rr * 0.92 + p * p * 5; if (x < 94) { pd(x, y, 1.2, cols[j], a); pd(x + 1, y, 1.2, cols[j], a * 0.8); if (j) pd(x - m_cos(an) * 2, y - m_sin(an) * 2, 1.2, cols[j], a * 0.5); } }
}
function works(cols, spots) { return function (e) { for (var i = 0; i < spots.length; i++) { var s = spots[i], u = (e.p - s[0]) / 0.4; if (u > 0 && u < 1) { e.q2 = u; burst(e, s[1], s[2], s[3], cols[i % cols.length]); } } }; }

/* 1 ---------------- Lantern Festival ---------------- */
function eave(x, w, y, h, wall, roof, lamp) { /* y = ground line, upturned roof */
  zr(x, y - h, w, h, wall); var r = m_max(3, m_round(w * 0.28)), j;
  for (j = 0; j < r; j++) { var g = m_round((r - 1 - j) * 1.1); zr(x - 2 + g, y - h - r + j, w + 4 - 2 * g, 1, roof); }
  zr(x - 3, y - h - 1, 2, 1, roof); zr(x + w + 1, y - h - 1, 2, 1, roof);
  if (lamp !== undefined) for (j = 2; j < w - 2; j += 4) zr(x + j, y - h + 2, 2, m_min(3, h - 3), lamp);
}
function pagoda(cx, y, tiers, w0, th, wall, roof, lamp) {
  for (var i = 0; i < tiers; i++) { var w = w0 - i * 3, yy = y - i * th; zr(cx - (w >> 1), yy - th, w, th, wall); zr(cx - (w >> 1) - 3, yy - th - 1, w + 6, 2, roof); zr(cx - (w >> 1) - 4, yy - th - 2, 2, 1, roof); zr(cx + (w >> 1) + 3, yy - th - 2, 2, 1, roof); if (w > 5) { zr(cx - (w >> 1) + 1, yy - th + 3, 2, th - 4, lamp); zr(cx + (w >> 1) - 2, yy - th + 3, 2, th - 4, lamp); } }
  zr(cx - 2, y - tiers * th - 3, 5, 2, roof); zr(cx, y - tiers * th - 8, 1, 6, roof);
}
function lant(x, y, z, M, a) { /* z 0 tiny .. 3 large */
  x = m_round(x); y = m_round(y);
  if (z === 0) { zr(x, y, 2, 2, M.l0); return; }
  if (z === 1) { zr(x, y - 1, 2, 6, M.l1); zr(x - 1, y, 4, 4, M.l1); zr(x, y + 1, 2, 3, M.c1); return; }
  var w = z === 2 ? 3 : 5, h = z === 2 ? 7 : 11, b = z === 2 ? M.l2 : M.l3, cc = z === 2 ? M.c2 : M.c3, j;
  for (j = 0; j < h; j++) { var u = j / (h - 1), hw = m_round(w * (u < 0.12 ? 0.55 : u < 0.25 ? 0.85 : u < 0.6 ? 1 : 1.3 - u * 0.62)); zr(x - hw, y + j, hw * 2 + 1, 1, b); if (j > h * 0.3 && j < h - 1) { var q = m_max(1, hw - (z === 2 ? 2 : 2)); zr(x - q, y + j, q * 2 + 1, 1, cc); } }
  if (z === 3) { zr(x - 2, y + h, 5, 1, M.k3); zr(x, y + h + 1, 1, 3, M.k3); }
}
var LL = null;
world({
  id: 'lanternfestival', wc: '#d88a90', wo: '#a0649c', wm: 0.55, wn: '#5a2c5c', ud: 4.2, bk: [12, 21, 31], bolts: [[44, 14], [74, 10]], spl: [[4, 124, 53, 61, 1]], name: 'Lantern Festival', how: 'Paper lanterns drift up over a river town; in rain and storm they are reeled in and tug at their strings by the water while umbrellas hurry along the bank',
  mats: { sky: [0, '#ffe0cc', '#ffa070', '#a82450'], moon: [0.3, '#fff6e0', '#ffe2a0', '#ffd9a0', { g: 0 }], cloud: [0.6, '#fff2e8', '#ffc09a', '#b83a5c'], h1: [1, '#fbb8a4', '#f27a62', '#8c1e4c'], h2: [2, '#f39488', '#dc5058', '#721a48'],
    l0: [1.5, '#ffcf6a', '#ffdf7a', '#ffc65a', { g: 0, ns: 1, nr: 1 }], l1: [2.5, '#f8a83c', '#ffb340', '#ff9a34', { g: 0, ns: 1 }], c1: [2.5, '#ffd874', '#ffe890', '#ffe48a', { g: 0, ns: 1 }],
    tf: [3, '#e87272', '#bc3a52', '#5a1844'], rf: [3, '#dc5c66', '#a42c4c', '#4c143e'], water: [2.8, '#f9b4a2', '#ee7a5e', '#701a4a', { g: 0.25 }], wf: [3, '#ffe2a0', '#ffd070', '#ffb84c', { e: 1, off: ['#f8a49a', '#d8606a', '#8a2c54'] }],
    tm: [4, '#d4505e', '#952a4a', '#481440'], rm: [4, '#bc3c54', '#7c2044', '#3a1038'], wm: [4, '#ffe2a0', '#ffd880', '#ffc65c', { e: 1, off: ['#f08a88', '#c04c5c', '#7a244e'] }],
    l2: [4.5, '#f39030', '#ff9c30', '#ff8a2c', { g: 0, ns: 1 }], c2: [4.5, '#ffd068', '#ffe484', '#ffe084', { g: 0, ns: 1 }], fr: [5, '#a83450', '#661c42', '#300e34'],
    l3: [5.5, '#ea7c28', '#fb8c28', '#f87a28', { g: 0, ns: 1 }], c3: [5.5, '#ffc85c', '#ffde78', '#ffda78', { g: 0, ns: 1 }], k3: [5.5, '#a02c40', '#8c2440', '#8a2040', { g: 0 }] },
  glow: { x: 72, y: 34, r: 78, c: ['#fff4e0', '#ffe09a', '#ff8a5a'], s: [0.7, 0.8, 0.62] }, sh: [0.7, 1.1, 0.9], rc: '#ffeade',
  build: function (M) {
    zr(0, 0, W, H, M.sky);
    zh(function (x) { return 40 - 13 * gs(x, 28, 20) - 9 * gs(x, 66, 12) - 15 * gs(x, 112, 24) - 2 * m_sin(x * 0.2); }, M.h1);
    zh(function (x) { return 44 - 9 * gs(x, 8, 16) - 7 * gs(x, 50, 14) - 6 * gs(x, 90, 18) - m_sin(x * 0.27); }, M.h2);
    zr(0, 50, W, 14, M.water);
    [[2, 9, 6], [14, 7, 8], [24, 11, 6], [38, 8, 9], [49, 10, 6], [62, 7, 7], [71, 9, 5]].forEach(function (h) { eave(h[0], h[1], 50, h[2], M.tf, M.rf, M.wf); });
    pagoda(98, 50, 5, 19, 6, M.tm, M.rm, M.wm);
    eave(76, 10, 51, 8, M.tm, M.rm, M.wm); eave(112, 14, 51, 11, M.tm, M.rm, M.wm); zr(70, 50, 58, 2, M.rm); eave(-4, 14, 51, 10, M.tm, M.rm, M.wm); zr(0, 50, 14, 2, M.rm);
    /* near quay with railing */
    zh(function (x) { return x < 60 ? 61 - 3 * gs(x, 0, 26) : 62 - 7 * gs(x, 128, 18); }, M.fr);
  },
  init: function (S) { S.L = []; for (var i = 0; i < 26; i++) S.L.push({ x: rR(0, 128), y: rR(-10, 60), z: i < 11 ? 0 : i < 19 ? 1 : i < 24 ? 2 : 3, ph: rR(0, 6) }); S.L[24].x = 60; S.L[24].y = 34; S.L[25].x = 82; S.L[25].y = 74; [[30, 26], [72, 10], [110, 30], [46, 48], [90, 40]].forEach(function (p, i) { S.L[19 + i].x = p[0]; S.L[19 + i].y = p[1]; }); },
  dyn: function (k, S, M) {
    ze(30, 12, 5, 5, M.moon);
    clouds(k, S, M.cloud, [[70, 11, 1, 1.2], [160, 20, 1.1, 0.8]]);
    strollers(k, S, M, [[20, 4, 52, 1], [66, -5, 52, 2], [104, 4, 53, 3], [130, -4.4, 52, 1]]);
    S.L.forEach(function (l, i) {
      var v = [1.6, 2.5, 3.4, 4.2][l.z], h = S.wr; l.y -= v * k.dt * (1 - h); l.x += (0.15 + k.wf * 3) * v * 0.35 * k.dt * (1 - h);
      if (l.y < -16) { l.y = l.z === 3 ? 66 : 46 + l.z * 5; l.x = l.z === 3 ? (l.x < 70 && l.x > 40 ? rR(74, 92) : rR(48, 66)) : l.z === 2 ? rR(20, 120) : rR(8, 122); }
      if (l.x > 134) l.x -= 140;
      /* moored low along the river when it rains */
      var n = l.z === 3 ? i - 24 : l.z === 2 ? i - 19 : i - 11, mx = l.z === 3 ? 56 + n * 27 : l.z === 2 ? 22 + n * 24 : l.z === 1 ? 8 + n * 16 : l.x, my = l.z === 3 ? 35 : l.z === 2 ? 41 : l.z === 1 ? 45 : 62, e = 1 - m_exp(-k.dt * 0.9 * h);
      if (h > 0.05) { l.x += (mx - l.x) * e; l.y += (my - l.y) * e; }
      var sw = m_sin(S.T * (0.5 + 1.1 * S.st) + l.ph) * (1 + l.z * 0.6) * (1 + S.st * 0.7) + h * k.wf * 7; l.sx = l.x + sw;
      if (h > 0.4 && l.z > 1) zl(l.sx, l.y + 7, l.x, 60, l.z === 3 ? M.k3 : M.l2);
      lant(l.sx, l.y, l.z, M);
    });
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 40, 5, 34);
    var n = k.w3[2] + k.w3[1] * 0.6;
    S.L.forEach(function (l) { if (l.z) warm(l.sx, l.y + l.z * 2, 3 + l.z * 3, 0.26 * n, '#ff8030'); if (l.y > 4 && l.y < 50 && l.z > 0) glim(S, M.water, l.sx, 53, 62, '#ffc868', 0.35 + 0.35 * n, 1 + l.z * 1.4); });
    [80, 92, 98, 104, 117].forEach(function (x) { glim(S, M.water, x, 53, 63, '#ffb850', 0.5 * S.la, 4 + 3 * S.wr); });
  },
  ev: [{ id: 'fireworks', mean: 900, dur: 14, night: true, ok: function (q) { return !q.day && !q.rain; }, draw: works([['#fff0c0', '#ffc860', '#ff9a50'], ['#ffe8f0', '#ff9ab0', '#ff6a8a']], [[0.02, 46, 27, 13], [0.3, 78, 20, 15], [0.58, 60, 24, 12]]) },
    { id: 'dragonboat', mean: 700, dur: 26, night: true, draw: function (e, q, c) { var x = -34 + e.p * 140, y = 53, M = c.st.pc.M, n = q.day, i, a = env(e.p, 0.05, 0.93), h = n ? '#8a2444' : '#3a1038', g = '#ffc050';
      for (i = 0; i < 28; i++) if (x + i < 95) { pd(x + i, y + 2, 4.9, h, a); pd(x + i, y + 3, 4.9, h, a); if (i > 1 && i < 26) pd(x + i, y + 4, 4.9, h, a); pd(x + i, y + 1, 4.9, g, a * (i % 4 < 2 ? 1 : 0.4)); }
      pdsp(['..gg.', '.gggg', '.gg..', '.gg..'], { g: g }, x + 26, y - 3, false, a, 4.9); pdsp(['g..', 'gg.', '.gg'], { g: g }, x - 2, y - 2, false, a, 4.9);
      for (i = 0; i < 5; i++) { pdsp(['hh', 'hh', 'hh'], { h: h }, x + 4 + i * 4, y - 2, false, a, 4.9); var o = m_sin(e.tt * 2.4) > 0 ? 1 : 0; if (x + 6 + i * 4 < 95) pd(x + 6 + i * 4 + o, y + 5, 4.9, '#ffe0b0', a * 0.8); } } }]
});

/* 2 ---------------- Campfire Ridge ---------------- */
function pinez(cx, by, h, hw, m, ln) { ln = ln || 0; var j, n = h < 15 ? 1 : m_max(3, m_round(h / 6)), t; for (t = 0; t < n; t++) { var y0 = by - h + t * h / n * 0.92, hh = h / n * 1.25, w = hw * (0.42 + 0.58 * (t + 1) / n); var q0 = ln * m_pow((by - y0) / h, 1.6), q1 = ln * m_pow(m_max(0, by - y0 - hh) / h, 1.6); zp([[cx + 0.5 + q0, y0], [cx + w + 0.5 + q1, y0 + hh], [cx - w + 0.5 + q1, y0 + hh]], m); } zr(cx - 0.5, by - 2, 2, 3, m); }
world({
  id: 'campfireridge', bk: [11, 19, 28], bolts: [[74, 1], [50, 2]], spl: [[38, 116, 52, 58], [10, 60, 58, 62]], ud: 5.6, name: 'Campfire Ridge', how: 'A camper fetches logs and feeds tall flames while mist slides through the valleys; rain brings a tarp over a fire gone to embers, a storm sends the camper into the glowing tent',
  mats: { sky: [0, '#e4f2ff', '#ffc49a', '#3a62c4'], sun: [0.3, '#fff8e0', '#fff0b0', '#f4f0dc', { g: 0 }], cloud: [0.5, '#ffffff', '#ffdcc0', '#5a80d4'], mi1: [1.5, '#f4faff', '#ffd8c4', '#6c90dc', { g: 0.3 }], mi2: [2.5, '#e4f2ff', '#f8c0c0', '#5478cc', { g: 0.3 }], mi3: [3.5, '#d0e6fc', '#d8a0c0', '#3e60b4', { g: 0.2 }], tarp: [6.1, '#ff9a4a', '#f08448', '#d87440', { g: 0 }], tar2: [6.1, '#ffc070', '#ffac68', '#f09a58', { g: 0 }], pole: [6.05, '#7a5490', '#643c78', '#58407c', { g: 0, nr: 1, ns: 1 }], v1: [1, '#bcdcf8', '#f09c98', '#3052b0'], v2: [2, '#94c2ec', '#c67aa0', '#28449a'], v3: [3, '#6ea4dc', '#8f62a4', '#213884'], v4: [4, '#4c84c6', '#64509a', '#1b2d70'],
    ridge: [5, '#3a68ac', '#463c86', '#16235c'], pine: [5.2, '#305a9c', '#3a3278', '#121c4e'], log: [5.4, '#6a4a86', '#5c3470', '#4a2c60', { g: 0 }], tentL: [5.5, '#ffb25c', '#ff9a4c', '#f08838', { g: 0, off: ['#f0945c', '#dc7860', '#7a4a8a'] }], tentR: [5.5, '#e07c48', '#d0643e', '#b8502e', { g: 0, off: ['#cc6c50', '#b05058', '#4e3478'] }], door: [5.6, '#ffe6a0', '#ffe08a', '#ffdc80', { e: 1, off: ['#8a4a78', '#6a3468', '#30225c'] }],
    pants: [5.95, '#5c4488', '#4c3478', '#4c4090', { g: 0, ns: 1 }], man: [5.95, '#d85c50', '#c04858', '#a83c54', { g: 0 }], skin: [5.95, '#ffd0a0', '#ffc088', '#ffb878', { g: 0, ns: 1, nr: 1 }], f1: [5.8, '#ff7a28', '#ff7424', '#ff6c20', { e: 1 }], f2: [5.8, '#ffb636', '#ffb636', '#ffae30', { e: 1 }], f3: [5.8, '#fff0b0', '#fff2b8', '#fff0b0', { e: 1 }], fr: [6, '#2c5090', '#302a6c', '#101844'] },
  glow: { x: 40, y: [16, 34, 28], r: 74, c: ['#ffffff', '#ffe6a6', '#8ab4ff'], s: [0.7, 0.85, 0.6] }, sh: [1, 0.9, 0.7], rc: '#eaf4ff',
  build: function (M) {
    zr(0, 0, W, H, M.sky);
    zp([[-4, 40], [14, 27], [22, 31], [36, 20], [46, 29], [54, 26], [68, 36], [80, 28], [92, 33], [108, 22], [130, 34], [130, 64], [-4, 64]], M.v1);
    zp([[-4, 36], [10, 40], [26, 34], [40, 41], [58, 35], [76, 42], [96, 34], [112, 39], [130, 32], [130, 64], [-4, 64]], M.v2);
    zh(function (x) { return 44 - 3 * m_sin(x * 0.09 + 1) - 2 * m_sin(x * 0.21) + (x > 60 ? 3 : 0); }, M.v3);
    zh(function (x) { return 50 - 3 * m_sin(x * 0.07 + 3.4) - 1.2 * m_sin(x * 0.3); }, M.v4);
    [4, 11, 17, 33, 39, 46].forEach(function (x, i) { pinez(x, 53, 8 + (i * 5) % 6, 3, M.v4); });
    zh(function (x) { return x < 36 ? 60 : 60 - 10 * (1 - m_pow(1 - clamp((x - 36) / 34, 0, 1), 2)) + (x > 110 ? (110 - x) * 0.12 : 0); }, M.ridge);
        zp([[96, 27], [81, 51], [100, 51]], M.tentL); zp([[96, 27], [100, 51], [112, 49]], M.tentR); zp([[94, 34], [87, 51], [97, 51]], M.door); zl(96, 27, 97, 24, M.tentR, 1); zl(96, 27, 94, 24, M.tentR, 1);
    zl(63, 51, 73, 49, M.log, 2); zl(63, 49, 73, 51, M.log, 2);
    zr(45, 53, 9, 3, M.log);
    zh(function (x) { return 63 - 4 * gs(x, 128, 34) - (x < 60 ? 1.5 : 0); }, M.fr);
  },
  init: function (S) { S.e = []; S.ea = 0; S.f = S.wr ? 0.4 : 1; S.mi = 0; S.fd = 0; },
  dyn: function (k, S, M) {
    var w = k.w3; ze(34, m_round(12 * w[0] + 26 * w[1] + 19 * w[2]) + 6 * w[0], 6, 6, M.sun);
    clouds(k, S, M.cloud, [[96, 13, 1, 1.3], [24, 22, 1.1, 1]]);
    /* mist rivers in the valleys */
    S.mi += k.dt * (3 + k.wf * 16); [[M.mi1, 37, 1, 0], [M.mi2, 42, -0.7, 60], [M.mi3, 48, 1.5, 120]].forEach(function (m, n) { for (var x = 0; x < W; x++) { var u = x - S.mi * m[2] + m[3], a = m_sin(u * 0.052) + 0.6 * m_sin(u * 0.113 + 1), h = a * 3.2 + 0.6; if (h > 0.5) for (var y = m_round(m[1] - h); y < m[1] + 2; y++) zs(x, y, m[0]); } });
    var ln = m_sin(S.wv * 0.5) * (0.5 + k.wf * 1.5) + k.wf * 4 * (0.4 + S.st); pinez(122, 52, 42, 10, M.pine, ln); pinez(110, 50, 25, 7, M.pine, ln * 0.7);
    var t = S.T, F, bend = k.wf * 4, j, y; S.fd = m_max(0, S.fd - k.dt * 0.22); S.f += ((k.storm ? 0.3 : k.rain || S.mx > 55 ? 0.42 : 1.12 + 0.3 * S.fd) - S.f) * k.dt * 1.4; F = S.f;
    [[M.f1, 6, 19, 0], [M.f2, 4.2, 13.5, 1.7], [M.f3, 2.5, 8, 3.1]].forEach(function (f, n) {
      var h = f[2] * F * (1 + 0.16 * m_sin(t * 4.1 + f[3]) + 0.09 * m_sin(t * 6.7 + f[3]));
      for (y = 0; y < h; y++) { var u = y / h, hw = f[1] * (0.45 + 0.55 * F) * m_pow(m_sin(m_min(1, 0.32 + u * 0.68) * PI), 0.8) * (u < 0.3 ? 1 : 1.05 - (u - 0.3) * 0.7), xo = m_sin(t * 3.2 - u * 3.8) * u * 2.8 + bend * u * u; for (j = m_round(68 + xo - hw); j <= m_round(68 + xo + hw); j++) zs(j, 49 - y, f[0]); }
      if (n < 2 && F > 0.8) { var u2 = (t * (0.7 + n * 0.2) + n * 0.5) % 1, r = (1 - u2) * (2.2 - n * 0.6); if (r > 0.5) ze(68 + bend * 1.2 + m_sin(t * 2 + n * 2) * 2.4, 47 - h - u2 * 8, r, r * 1.3, f[0]); }
    });
    /* camper: sits, strolls to the woodpile and back, feeds the fire. Never crosses the flames: only in a storm, past the embers, to the tent */
    function gy(x) { return 60 - 10 * (1 - m_pow(1 - clamp((x - 36) / 34, 0, 1), 2)); }
    for (j = 0; j < 3; j++) zr(24 + j * 1, 55 - j * 2, 9 - j * 2, 2, j % 2 ? M.tentR : M.log);
    if (S.mx === undefined) { S.mx = k.storm ? 88 : 47; S.ms = 0; S.mt = 0; }
    var goal = S.st > 0.4 ? 88 : S.wr > 0.4 ? 47 : [47, 35, 50][S.ms], dm = goal - S.mx, mv = m_abs(dm) > 0.4; if (S.st > 0.4 || S.wr > 0.4) { S.ms = 0; S.mt = 0; }
    if (mv) S.mx += (dm > 0 ? 1 : -1) * m_min(m_abs(dm), k.dt * 5.5); else { S.mt += k.dt; if (S.ms === 2 && S.mt > 0.9 && S.mt - k.dt <= 0.9) S.fd = 1; if (S.mt > [9, 1.4, 1.8][S.ms]) { S.mt = 0; S.ms = (S.ms + 1) % 3; } }
    var P2 = { h: M.log, s: M.skin, m: M.man, p: M.pants }, X = m_round(S.mx), carry = S.ms === 2 && S.mt < 0.9;
    if (!mv && goal === 47) { zsp(['...hhhh...', '..hhhhhh..', '..hhssss..', '...sssss..', '....sss...', '..mmmmm...', '.mmmmmmm..', '.mmmmmmmmm', '.mmmmmmmss', '.mmmmmm...', '.ppppppppp', '.pppppppp.', '.pp....ppp'], P2, X - 1, 41); if (S.wr < 0.5) zl(X + 9, 49, X + 14, 46 + m_round(m_sin(t * 0.9) * 1.5), M.log); }
    else if (S.mx < 87.6) { var st = mv && m_sin(S.mx * 1.3) > 0, by = m_round(gy(X + 4)) - 14 + (S.mx > 56 ? 2 : 0), fl = mv ? dm < 0 : S.ms === 1; zsp(['..hhhh..', '.hhhhhh.', '.hhssss.', '..sssss.', '...sss..', '.mmmmmm.', 'mmmmmmmm', 'mmmmmmmm', 'mmmmmmss', '.mmmmm..', '.ppppp..', '.ppppp..', st ? '.pp.pp..' : '..ppp...', st ? 'pp...pp.' : '..ppp...'], P2, X, by, fl); if (carry) zr(X + (mv ? 2 : 4), by + 7, 8, 3, M.log); }
    if (S.wr > 0.02) { var ty = 27 - (1 - S.wr) * 46, fp = m_round(m_sin(S.wv * 1.2) * (0.6 + S.st * 1.4)); zl(44, ty + 6, 45, 54, M.pole, 1); zl(82, ty + 6, 81, 52, M.pole, 1); zp([[41, ty + 7 + fp], [62, ty], [86, ty + 6 - fp], [86, ty + 12 - fp], [62, ty + 6], [41, ty + 13 + fp]], M.tarp); zp([[41, ty + 7 + fp], [62, ty], [62, ty + 6], [41, ty + 13 + fp]], M.tar2); }
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 70, 9, 36, '#ffffff'); var n = 0.4 * k.w3[0] + 0.8 * k.w3[1] + k.w3[2], fl = 1 + 0.06 * m_sin(S.T * 4.3), i, q;
    warm(68, 44, 17, 0.42 * n * S.f * fl, '#ff7a2c'); warm(68, 50, 26, 0.15 * n * S.f * fl, '#ff6a2c'); warm(92, 44, 9, 0.14 * S.la * n, '#ffb040');
    S.ea += k.dt * (3.4 + 9 * S.fd) * m_max(0, S.f - 0.3); while (S.ea > 1) { S.ea--; S.e.push({ x: 68 + rR(-2, 2), y: 34, a: 0, l: rR(3.5, 6.5), ph: rR(0, 6), b: rU() }); }
    for (i = S.e.length - 1; i >= 0; i--) { q = S.e[i]; q.a += k.dt; if (q.a > q.l) { S.e.splice(i, 1); continue; } q.y -= (4 + q.b * 3) * k.dt; q.x += (k.wf * 14 + 0.5) * k.dt * (0.5 + q.b); var x = q.x + m_sin(q.a * 1.4 + q.ph) * 2.4, a = m_min(1, (q.l - q.a) * 0.8), cc = q.a < q.l * 0.5 ? '#ffd070' : '#ff8438'; px(x, q.y, cc, a); if (q.b > 0.5) px(x + 1, q.y, cc, a * 0.8); }
  },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 16; i++) pd(92 - p * 46 + i, 8 + p * 20 - i * 0.44, 0.9, '#ffffff', a * (1 - i / 16)); } },
    { id: 'owl', mean: 800, dur: 12, night: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var x = 88 - e.p * 100, y = 26 + m_sin(e.p * 5) * 5, up = m_sin(e.tt * 5) > 0 && e.tt % 4 < 2, a = env(e.p, 0.1, 0.9), P2 = { a: q.day ? '#fffaf0' : q.dusk ? '#fff0d8' : '#dce8ff', b: q.day ? '#d8a878' : '#a88cc0' };
      pdsp(up ? ['aa.......aa', '.aaa...aaa.', '..aaabaaa..', '....aaa....', '.....b.....'] : ['...........', '....aba....', '..aaaaaaa..', '.aaaaaaaaa.', 'aab..b..baa'], P2, x, y, false, a, 5); } }]
});

/* 3 ---------------- Canal Town ---------------- */
function canalHouse(x, w, top, base, g, m, tr, win, door) {
  var cx = x + (w >> 1), gh = m_round(w * 0.55), i, y; zr(x, top + gh, w, base - top - gh, m);
  if (g === 0) for (i = 0; i <= gh; i++) { var s = m_min(w >> 1, 1 + m_floor(i / 2) * 2); zr(cx - s, top + i, s * 2 + (w & 1), 1, m); }
  else if (g === 1) for (i = 0; i <= gh; i++) { var u = i / gh, b = m_round((w / 2) * (u < 0.35 ? 0.42 : 0.42 + 0.58 * m_pow((u - 0.35) / 0.65, 1.5))); zr(cx - b, top + i, b * 2 + (w & 1), 1, m); }
  else zp([[cx + 0.5, top], [x + w, top + gh], [x, top + gh]], m);
  if (g === 1) zr(cx - 2, top - 1, 4 + (w & 1), 1, tr);
  zr(cx - 1, top + gh - 3, 2, 2, win); zr(x, top + gh, w, 1, tr);
  for (y = top + gh + 3; y < base - 8; y += 6) for (i = 0; i < (w > 13 ? 3 : 2); i++) { var n = w > 13 ? 3 : 2, xx = m_round(x + (i + 0.5) * w / n - 1); zr(xx, y, 2, 3, win); }
  zr(cx - 1, base - 5, 3, 5, door); if (w > 11) { zr(x + 2, base - 5, 2, 3, win); zr(x + w - 4, base - 5, 2, 3, win); }
}
world({
  id: 'canaltown', bk: [9, 16, 25], bolts: [[56, 8], [70, 6]], spl: [[2, 126, 52, 62, 1], [2, 126, 52, 62, 1], [4, 46, 46, 49]], ud: 5.05, name: 'Canal Town', how: 'Barges and rowing boats pass under the bridge as a cyclist crosses it; rain rings the canal and brings out umbrellas, a storm sends every boat to its mooring to rock',
  mats: { sky: [0, '#e2faf4', '#ffd2ac', '#2a8a98'], cloud: [0.6, '#ffffff', '#ffe8d0', '#4aa8b0'], b1: [1, '#b4ecE4', '#f0a69a', '#1f7488'], b2: [2, '#84d6d4', '#c07c96', '#1a6078'], w2: [2, '#fff0b0', '#ffe090', '#ffcc68', { e: 1, off: ['#c4f0ea', '#dca0a4', '#2c7c8e'] }], h1: [3, '#4fb8c0', '#8a5c90', '#174e68'], h2: [3, '#3aa2b2', '#7a4c86', '#13425c'], h3: [3, '#66c8c4', '#9c6890', '#1c5a70'], tr: [3, '#d8f8f0', '#f0bca8', '#3c8e9c'], win: [3, '#fff2b4', '#ffe28a', '#ffd066', { e: 1, off: ['#b4ecec', '#c890a4', '#2f7488'] }], dr: [3, '#f08c60', '#d05c5c', '#8a3c58', { g: 0 }],
    water: [2.9, '#8ce0dc', '#d88c98', '#175c78', { g: 0.3 }], wv: [2.95, '#b0f0ea', '#eca8a4', '#236e88', { g: 0.2, ns: 1 }], cy: [5.05, '#f05c5c', '#d84c5c', '#c85468', { g: 0 }], cw: [5.05, '#3c5078', '#3a2858', '#7c94b8', { g: 0, ns: 1, nr: 1 }], bt2: [4.4, '#f4b03c', '#eca044', '#c08444', { g: 0 }], bt3: [4.3, '#7c60c0', '#6c4494', '#6450a0', { g: 0 }], quay: [4, '#2f8ca0', '#623e7c', '#103850'], boat: [4.5, '#e8704c', '#d85850', '#b04650', { g: 0 }], sail: [4.5, '#fff6e0', '#ffe4c0', '#f0d8b0', { g: 0 }], bridge: [5, '#26788e', '#4c3270', '#0d2c46'], brt: [5, '#5cb4bc', '#86588c', '#2c6880'], lamp: [5.2, '#fff4c0', '#ffeaa0', '#ffe08c', { e: 1, off: ['#c8f0ec', '#dca8ac', '#4c94a0'] }] },
  glow: { x: 64, y: [8, 34, 24], r: 74, c: ['#ffffff', '#fff0b0', '#8ae0c8'], s: [0.7, 0.85, 0.5] }, sh: [1.1, 0.8, 0.75], rc: '#effffc',
  build: function (M) {
    zr(0, 0, W, H, M.sky);
    /* far church and roofs */
    zr(60, 20, 7, 26, M.b1); zp([[63.5, 3], [67, 20], [60, 20]], M.b1); zr(58, 19, 11, 2, M.b1); [[0, 12, 24], [13, 12, 20], [40, 14, 23], [70, 11, 19], [82, 13, 15], [110, 18, 20]].forEach(function (h) { zp([[h[0] + h[1] / 2, h[2]], [h[0] + h[1], h[2] + 7], [h[0] + h[1], 46], [h[0], 46], [h[0], h[2] + 7]], M.b1); });
    [[50, 9, 27, 2], [59, 10, 24, 0], [69, 9, 28, 1]].forEach(function (h) { canalHouse(h[0], h[1], h[2], 46, h[3], M.b2, M.b2, M.w2, M.b2); });
    [[-3, 12, 21, 1, M.h1], [9, 13, 18, 0, M.h3], [22, 11, 23, 2, M.h2], [33, 14, 19, 1, M.h1], [78, 13, 17, 0, M.h2], [91, 12, 12, 1, M.h3], [103, 13, 14, 2, M.h1], [116, 14, 11, 0, M.h2]].forEach(function (h) { canalHouse(h[0], h[1], h[2], 47, h[3], h[4], M.tr, M.win, M.dr); });
    zr(0, 49, W, 15, M.water); zr(0, 47, 49, 3, M.quay); zr(76, 47, 52, 3, M.quay);
    /* stone bridge in front */
    for (var x = 60; x < W; x++) { var u = (x - 97) / 37, top = m_round(47 + 9 * u * u), v = (x - 97) / 21; for (var y = top; y < H; y++) if (m_abs(v) >= 1 || y < 64 - 12.5 * m_sqrt(1 - v * v)) zs(x, y, y === top + 1 ? M.brt : M.bridge); if (m_abs(v) < 1) { var ay = m_round(64 - 12.5 * m_sqrt(1 - v * v)); if (ay > top + 3) zs(x, ay - 1, M.brt); } }
    [70, 97, 122].forEach(function (x) { var y = m_round(47 + 9 * m_pow((x - 97) / 37, 2)); zr(x, y - 8, 1, 8, M.bridge); zr(x - 1, y - 11, 3, 3, M.lamp); });
  },
  init: function (S) { S.bt3 = [[24, 5.2, 0], [-38, 3.6, 1], [112, -4.4, 2]].map(function (b) { return { x: b[0], v: b[1], k: b[2], sp: 1 }; }); S.bk = 4; S.wo = 0; },
  dyn: function (k, S, M) {
    clouds(k, S, M.cloud, [[80, 9, 0.9, 1.1], [180, 13, 1, 0.8]]); var T = S.T, i, x, y;
    /* paper wave strips slide across the canal, higher in wind */
    S.wo += k.dt * (3 + k.wf * 14); for (x = 0; x < W; x++) for (i = 0; i < 3; i++) { var u = x + S.wo * (i % 2 ? -1 : 1) * (0.7 + i * 0.3) + i * 23, h = m_sin(u * 0.17 + i) + 0.5 * m_sin(u * 0.07); if (h > 0.25 - S.st * 0.5) { zr(x, 52 + i * 4 - (h > 0.9 - k.wf * 0.6 ? 1 : 0), 1, 1 + (k.wf > 0.4 ? 1 : 0), M.wv); } }
    var bay = [46, 13, 98]; S.bt3.forEach(function (b) {
      var tgt = bay[b.k], e = S.st; b.x += k.dt * b.v * (1 - e) + (tgt - b.x) * e * k.dt * 0.6; if (b.x > 156) b.x = -28 - rU() * 16; if (b.x < -30) b.x = 154 + rU() * 14;
      x = m_round(b.x); y = 54 + b.k % 2 + m_round(m_sin(T * (0.9 + S.st) + b.k * 2) * (0.5 + S.st * 0.9)); var d = b.v > 0 ? 1 : -1;
      if (b.k === 0) { zp([[x - 13, y - 1], [x + 14, y - 1], [x + 10, y + 5], [x - 11, y + 5]], M.boat); zr(x - 9, y - 6, 13, 5, M.sail); zr(x - 10, y - 7, 15, 1, M.boat); zr(x - 7, y - 5, 3, 3, M.win); zr(x - 2, y - 5, 3, 3, M.win); zr(x + 7, y - 5, 2, 4, M.dr); }
      else if (b.k === 1) { zp([[x - 15, y - 1], [x + 16, y - 1], [x + 13, y + 5], [x - 13, y + 5]], M.bt2); zr(x - 13, y - 5, 6, 4, M.bt3); zr(x - 6, y - 4, 6, 3, M.cy); zr(x + 1, y - 5, 5, 4, M.bt3); zr(x + 8, y - 6, 5, 5, M.sail); zr(x + 9, y - 5, 2, 2, M.win); }
      else { zp([[x - 8, y], [x + 9, y], [x + 6, y + 4], [x - 5, y + 4]], M.bt3); if (S.st < 0.5) { zr(x - 1, y - 5, 3, 5, M.boat); zr(x - 1, y - 7, 2, 2, M.sail); var o = m_sin(T * 1.8) * 3; zl(x + 1, y - 3, x + 5 + o, y + 3, M.bt2); if (S.wr > 0.5) { zr(x - 4, y - 9, 9, 2, M.cy); zr(x - 2, y - 10, 5, 1, M.cy); } } }
    });
    /* bridge traffic: cyclist when dry, umbrellas when wet */
    function deck(x) { return 47 + 9 * m_pow((x - 97) / 37, 2); } S.bk += k.dt * 11; if (S.bk > 118) S.bk = -30; x = 60 + S.bk; if (S.bk > -4 && S.wr < 0.5 && S.sn < 0.5 && x < 133) { y = m_round(deck(x)); var pd1 = m_sin(T * 7) > 0; zr(x - 4, y - 3, 3, 3, M.cw); zr(x + 2, y - 3, 3, 3, M.cw); zl(x - 2, y - 3, x + 3, y - 4, M.cw); zr(x - 1, y - 8, 3, 4, M.cy); zr(x, y - 10, 2, 2, M.sail); zr(x + (pd1 ? 0 : 1), y - 4, 1, 3, M.cw); }
    strollers(k, S, M, [[10, 5, function (x) { return x < 60 ? 49 : deck(x) + 1; }, 1], [56, -4.4, function (x) { return x < 60 ? 49 : deck(x) + 1; }, 3], [100, 4, function (x) { return x < 60 ? 49 : deck(x) + 1; }, 2], [136, -5.2, function (x) { return x < 60 ? 49 : deck(x) + 1; }, 1]]);
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 40, 21, 20, '#ffffff'); var i, a = 0.25 + 0.5 * S.la * (1 - 0.6 * k.w3[0]);
    [3, 12, 19, 27, 36, 43, 53, 63, 73, 84, 97, 110, 122].forEach(function (x, i) { glim(S, M.water, x, 50 + (i % 2), 63, S.la > 0.5 ? '#ffd070' : '#ffffff', a, 4 + (i % 3) + k.wf * 3); });
    [70, 97, 122].forEach(function (x) { warm(x, 47 - 9 + 9 * m_pow((x - 97) / 37, 2), 6, 0.4 * S.la * (1 - 0.6 * k.w3[0]), '#ffa040'); });
    for (i = 0; i < 4; i++) warm(10 + i * 34, 38, 12, 0.1 * S.la * (1 - k.w3[0]), '#ff9040');
  },
  ev: [{ id: 'swans', mean: 600, dur: 26, night: true, ok: function (q) { return !q.rain; }, draw: function (e, q) { var a = env(e.p, 0.08, 0.92), i; for (i = 0; i < 2; i++) pdsp(['ww......', 'bww.....', '.ww.....', '.ww..www', '.wwwwwww', '.wwwwww.'], { w: q.night ? '#e0f4ff' : '#ffffff', b: '#ff8a4a' }, 84 - e.p * 84 + i * 12, 51 + i * 2 + (m_sin(e.tt + i) > 0 ? 1 : 0), false, a, 4.4); } },
    { id: 'balloon', mean: 1200, dur: 34, ok: function (q) { return !q.night && !q.rain && q.wind < 22; }, noNight: true, draw: function (e, q) { var a = env(e.p, 0.1, 0.88), x = 62 + e.p * 26, y = 22 - e.p * 14; pdsp(['..rrwrr..', '.rrrwrrr.', 'rrrwwwrrr', 'rrrwwwrrr', 'rrrwwwrrr', '.rrwwwrr.', '..rrwrr..', '...r.r...', '...bbb...', '...bbb...'], { r: '#ff8058', w: '#fff2d0', b: '#c05a70' }, x, y, false, a, 3.5); } }]
});

/* 4 ---------------- Savanna ---------------- */
var GIR = ['............h.h..', '............hhh..', '............hhhh.', '............hhhhh', '............hhhhh', '...........gghh..', '...........gg....', '..........gsg....', '..........ggg....', '.........gsg.....', '.........ggg.....', '........ggsg.....', '........gggg.....', '.gggggggggsg.....', 'gggssggsgggg.....', 'tggssggssggg.....', 'tgggggggssgg.....', 't.gssgggggg......', '..gssggsggg......'];
var ELE = ['......bbbbbbb.........', '....bbbbbbbbbb.eee....', '...bbbbbbbbbbbeeeehh..', '..bbbbbbbbbbbbeeeehhh.', '.bbbbbbbbbbbbbeeeehhhh', '.bbbbbbbbbbbbbeeeehhhh', 'tbbbbbbbbbbbbbbeeehhhh', 'tbbbbbbbbbbbbbbbbbwhhh', 't.bbbbbbbbbbbbbb.wwhhh', '..bbbbbbbbbbbbbb...whh', '..bbbbbbbbbbbbb.....hh'];
var CALF = ['...bbbbb.ee...', '.bbbbbbbeeehh.', 'bbbbbbbbeeehhh', 'bbbbbbbbbeehhh', 'bbbbbbbbbbb.hh', '.bbbbbbbbb..hh'];
function acacia(cx, by, h, w, m, m2) { zl(cx, by, cx - 1, by - h * 0.45, m, w > 20 ? 3 : 1); zl(cx - 1, by - h * 0.45, cx - w * 0.28, by - h + 4, m, w > 20 ? 2 : 1); zl(cx - 1, by - h * 0.4, cx + w * 0.26, by - h + 4, m, w > 20 ? 2 : 1); zl(cx, by - h * 0.5, cx, by - h + 3, m, 1); ze(cx, by - h + 1, w * 0.36, w * 0.1 + 1, m2); ze(cx - w * 0.27, by - h + 3, w * 0.24, w * 0.07 + 1, m2); ze(cx + w * 0.26, by - h + 3.5, w * 0.25, w * 0.07 + 1, m2); }
world({
  id: 'savanna', wc: '#e09c68', wo: '#94589c', wm: 0.8, wf: 0.95, wk: 0.55, wn: '#4a3468', bk: [13, 23, 34], bolts: [[34, 12], [56, 10]], spl: [[2, 100, 57, 61]], name: 'Savanna', how: 'Giraffes and elephants amble past a huge low sun or moon; when rain curtains sweep the plain the herd gathers by the acacia with the calf in the middle, and a storm bends the grass flat',
  mats: { sky: [0, '#fff0b8', '#ffb04c', '#7c3a6c'], disc2: [0.3, '#fff6cc', '#ffc858', '#a45a6c', { g: 0.3, ns: 1 }], sun: [0.5, '#fffdee', '#fff0a0', '#ffe8b0', { g: 0 }], cloud: [0.8, '#fffbe8', '#ffd488', '#9c5470'], m1: [1, '#ffd884', '#ff8c3e', '#68305e'], m2: [2, '#ffc05c', '#f06c34', '#5a2852'], ac: [2.5, '#f8a848', '#d8542e', '#4c2048'], pl: [3, '#fbaa48', '#dc5230', '#481e46'],
    gir: [4, '#e8703c', '#a83434', '#e08a54', { g: 0 }], gs: [4, '#fbb468', '#d86040', '#a04c58', { g: 0 }], ele: [4, '#a86488', '#7a2c50', '#a070a0', { g: 0 }], ear: [4, '#c480a0', '#983c58', '#bc8cb4', { g: 0 }], tusk: [4, '#fffbe8', '#ffe8c0', '#fff0d8', { g: 0, ns: 1 }], gr: [5, '#ee8638', '#b83a34', '#38163e'], tree: [5.5, '#cc5c3c', '#8a2a3c', '#2c1036'], leaf: [5.6, '#dc7038', '#9c3038', '#36143c'], fr: [6, '#e07038', '#94283a', '#2a0f34'] },
  glow: { x: 74, y: [22, 34, 26], r: 80, c: ['#fffbe0', '#fff0a0', '#ff9a70'], s: [0.65, 0.8, 0.6] }, sh: [0.6, 1, 0.9], rc: '#fff2d8',
  build: function (M) {
    zr(0, 0, W, H, M.sky);
    zp([[-2, 40], [6, 32], [30, 32], [36, 39], [64, 41], [96, 38], [102, 31], [118, 31], [124, 37], [130, 37], [130, 64], [-2, 64]], M.m1);
    zh(function (x) { return 43 - 1.5 * m_sin(x * 0.06 + 2); }, M.m2); zh(function (x) { return 47 - m_sin(x * 0.05); }, M.pl);
    acacia(12, 48, 14, 16, M.ac, M.ac); acacia(40, 47, 10, 11, M.ac, M.ac); acacia(90, 47, 9, 10, M.ac, M.ac);
    zh(function (x) { return 57 - 1.2 * m_sin(x * 0.07 + 1); }, M.gr);
    acacia(114, 63, 47, 40, M.tree, M.leaf);
  },
  init: function (S) { S.wx = 8; S.ph = 0; },
  dyn: function (k, S, M) {
    var w = k.w3, sy = m_round(24 * w[0] + 33 * w[1] + 25 * w[2]), i, j; ze(74, sy, 20, 20, M.disc2); ze(74, sy, 15, 15, M.sun);
    clouds(k, S, M.cloud, [[20, 23, 1, 0.9], [100, 14, 1.1, 0.7]]);
    var hu = S.hu = (S.hu || 0) + ((S.wr > 0.5 ? 1 : 0) - (S.hu || 0)) * (1 - m_exp(-k.dt * 0.45)), hs = smooth01(hu, 0, 1); S.wx += k.dt * 2.2 * (1 - hs); var P = 178, gp = { g: M.gir, h: M.gir, s: M.gs, t: M.gir }, ep2 = { b: M.ele, e: M.ear, h: M.ele, w: M.tusk, t: M.ele };
    function at(o, hx) { var x = ((S.wx + o) % P + P) % P - 34; return m_round(x + (hx - x) * hs); }
    function legs(x, y, L, h, th, m, st) { for (var i = 0; i < 4; i++) { var a = x * st + [0, 0.5, 0.25, 0.75][i] * TAU, dx = m_round(m_sin(a) * 1.6), up = m_cos(a) > 0.5 ? 1 : 0; for (var j = 0; j < h - up; j++) zr(x + L[i] + m_round(dx * j / h), y + j, th, 1, m); } }
    [[74, 0, 78], [96, 3, 60]].forEach(function (g) { var x = at(g[0], g[2]), y = 29 + g[1], b = m_sin(S.wx * 0.5 + g[0]) > 0.4 ? 1 : 0; zsp(GIR.slice(0, 13), gp, x + b, y); zsp(GIR.slice(13), gp, x, y + 13); legs(x + 1, y + 19, [0, 8, 2, 6], 10 - g[1], 2, M.gir, 0.6); });
    var ex = at(30, 34); zsp(ELE, ep2, ex, 42); legs(ex + 2, 53, [0, 9, 3, 11], 5, 3, M.ele, 0.5); var ts = m_round(m_sin(S.T * 0.9)); zr(ex + 20 + ts, 53, 2, 2, M.ele); 
    var cx = at(10, 57); zsp(CALF, ep2, cx, 48); legs(cx + 1, 54, [0, 6, 2, 8], 4, 2, M.ele, 0.7); zr(cx + 12, 54, 2, 1, M.ele);
    ex = at(134, 66); zsp(ELE, ep2, ex, 42); legs(ex + 2, 53, [0, 9, 3, 11], 5, 3, M.ele, 0.5); zr(ex + 20, 53, 2, 2, M.ele);
    /* front grass blades */
    for (i = -1; i < 44; i++) { var bx = i * 3 + 1, h = 3 + (hsh(i * 3.3) * 4 | 0) + (bx > 60 ? 1 : 0), l = m_round((k.wf * 4 + 0.7) * (0.6 + 0.4 * m_sin(S.wv * 0.6 - i * 0.35))); zp([[bx - 1, 64], [bx + 1 + l, 63 - h], [bx + 3, 64]], M.fr); } zr(0, 62, W, 2, M.fr);
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 46, 33, 30);
    /* leaning curtains of rain far out on the plain */
    if (S.wr > 0.05) for (var n = 0; n < 3; n++) { var x0 = ((n * 62 + S.cx * 2.4) % 186) - 40, col = k.w3[2] > 0.5 ? '#8a94cc' : '#5c6c98'; for (var y = 14; y < 48; y++) for (var i = 0; i < 20; i++) if (i % 5 < 3) pd2(x0 + i + y * (0.15 + k.wf * 0.6), y, 2.9, col, S.wr * 0.42); }
  },
  ev: [{ id: 'flock', mean: 420, dur: 15, night: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var i, a = env(e.p, 0.12, 0.88), col = q.day ? '#d06048' : q.dusk ? '#9c3038' : '#ffe0c0'; for (i = 0; i < 7; i++) { var s = i % 2 ? 1 : -1, r = m_ceil(i / 2); bird(m_round(100 - e.p * 108 + r * 6), m_round(22 + s * r * 2.6 + m_sin(e.p * 7) * 2), m_sin(e.tt * 5 + i) > 0, col, a, 3.5); } } }]
});

/* 5 ---------------- Rooftop Cats ---------------- */
/* Five pages of one pop-up book: see def.pal (palette per weather), def.gl (light per weather) and S.W (eased weather weights) */
/* two individuals. Ink (A): tall, slim, long neck, big ears, thin curling tail. Biscuit (B): short, round, striped, nicked ear, bushy tail.
   B letters: o ginger, s stripe, w white, n nose, k dark, e eye */
/* bodies without heads; the heads are CH below. AB sitting, AS sitting side-on, AW walking, CATK creeping, CATJ leaping, CATR stretching */
var AB = ['...ccccccc...', '....ccccc....', '....ccccc....', '....ccccc....', '....ccccc....', '...ccccccc...', '...ccccccc...', '...ccccccc...', '..ccccccccc..', '..ccccccccc..', '..ccccccccc..', '.ccccccccccc.', '.ccccccccccc.', '..ccccccccc..'];
var AS = ['.cccc........', '.cccc........', '.ccccc.......', '..cccccc.....', '...cccccc....', '....ccccccc..', '....ccccccc..', '....cccccccc.', '....cc.ccccc.', '....cc.cccccc', '....cc.cccccc', '....cc.cccccc', '....cc..ccccc', '...ccc.cccccc'];
var AF = ['..ccccccccc..', '.ccccccccccc.', '.ccccccccccc.', '.ccmmcccmmcc.', '.ccmmcccmmcc.'];
var AW = ['...cccccccccccccccc..', '..ccccccccccccccccc..', '..ccccccccccccccccc..', '..ccccccccccccccccc..', '..cccccc.....ccccc...', '..cccc.......cccc....'];
var AL = [['..cc.cc....cc.cc.....', '.cc...cc..cc...cc....', '.c.....c..c.....c....', '.cc....cc.cc....cc...'], ['...cccc....ccc.......', '....cc.....cc........', '....cc.....cc........', '....ccc....ccc.......']];
var BB = ['...ooooosssooo...', '..oosooosooooso..', '.oooooosssooooo..', 'osssoooosoooossso', 'ooooooosssooooooo', 'osssoooosoooossso', 'ooooooooooooooooo', '.ooooooooooooooo.'];
var BF = ['...ooooooooooo...', '..ooowwwwwwwooo..', '.osoowwwwwwwooso.', 'ooooowwwwwwwooooo', 'ossowwwooowwwosso', 'oooowwwooowwwoooo'];
var BLF = ['...ooooosooso....', '.oosoosoosoosoo..', 'oosoosoosoosoosoo', 'oosoosoosoosoosoo', 'ooooooosoosoosooo', 'ooooooooooooooooo', 'ooooooooooooooooo', 'wwwwwoowwwwoooooo'];
var BW = ['....ooooooooooo.....', '..oosoosoosoosoo....', '.ooosoosoosoosooo...', '.ooosoosoosoosooo...', '.oooosoosoosooooo...', '.oooooooooooooooo...', '..ooowwwwwwwoooo....', '..ooowwwwwwwoooo....'];
var BG = [['..oo..oo..oo..oo....', '..ww..ww..ww..ww....'], ['...oooo....oooo.....', '...wwww....wwww.....']];
var BH = ['......ooooooooo....', '....oosoosoosooso..', '...ooosoosoosoosoo.', '...ooosoosoosoosooo', '...oooosoosoosooooo', '...oooooooooooooooo', '...ooo..ooo.oo.oooo', '..www..www..ww.wwww'];
/* The cats' heads, drawn once: 3 views x moods, all facing left (flip for right). o/c fur, s stripe, w/m muzzle, n nose, k dark, e iris, h highlight, p inner ear, t tongue, l shut lid */
var CH = {
  B: { f: { e: [[3, 7, 3], [9, 7, 3]], g: ['..o.........o..', '.ooo.......ooo.', '.opoo.....oopo.', '.opoosososoopo.', 'ooooosososooooo', 'ooooooosooooooo', 'ooooooooooooooo', 'ooohkeooohkeooo', 'sookkeoookkeoos', 'oooeeeoooeeeooo', 'sooowwnnnwwooos', 'oooowwwnwwwoooo', '.oowwkwkwkwwoo.', '.oowwwkwkwwwoo.', '..ooowwwwwooo..', '....ooooooo....'] },
    q: { e: [[1, 7, 2], [6, 7, 3]], g: ['..o.........o..', '..oo.......ooo.', '.ooo......oopo.', '.oosososoooopoo', '.oosososooooooo', 'ooooosooooooooo', 'ooooooooooooooo', 'ohkooohkeoooooo', 'okkoookkeooooss', 'oeeoooeeeoooooo', 'owwnnnwwoooooss', 'wwwwnwwwooooooo', '.wkwkwkwwooooo.', '.wwkwkwwwoooo..', '..wwwwwooooo...', '....ooooooo....'] },
    s: { e: [[4, 6, 3]], g: ['.....o......o..', '....oo.....ooo.', '....ooo...oopo.', '...oosososoopo.', '...oosososooooo', '...oooooooooooo', '...ohkeoooooooo', '..ookkeooooosss', '..ooeeeoooooooo', '.nnwwwwooooosss', '.wwkwwwoooooooo', '.kkwwwwoooooso.', '..wwwwwooooooo.', '...wwwwoooooo..', '...wwwooooooo..', '.....wooooooo..'] } },
  A: { f: { e: [[2, 7, 3], [8, 7, 3]], g: ['.c.........c.', '.cc.......cc.', '.cpc.....cpc.', '.cppc...cppc.', '.ccccccccccc.', 'ccccccccccccc', 'ccccccccccccc', 'cchveccchvecc', 'ccevecccevecc', 'ccevecccevecc', 'cccccnnnccccc', 'ccccmmnmmcccc', '.cccmkmkmccc.', '..cccmkmccc..', '....ccccc....'] },
    q: { e: [[1, 7, 2], [6, 7, 3]], g: ['.c.........c.', '.cc.......cc.', '.ccc.....cpc.', '.cccc...cppc.', '.ccccccccccc.', 'ccccccccccccc', 'ccccccccccccc', 'chvccchvecccc', 'cevcccevecccc', 'cevcccevecccc', 'cccnnnccccccc', 'cmmmnmmcccccc', '.mmkmkmccccc.', '..mmkmccccc..', '....ccccc....'] },
    s: { e: [[3, 7, 3]], g: ['.....c....c..', '.....cc..ccc.', '....ccc..cpc.', '....ccccccpc.', '...ccccccccc.', '..ccccccccccc', '..ccccccccccc', '..chveccccccc', '..ceveccccccc', '..ceveccccccc', '.nmcccccccccc', '.mmmccccccccc', '.kkmcccccccc.', '..mmcccccc...', '....cccc.....'] } } };
function catHead(w, v, look) {
  var key = v + look, C = CH[w]; if (C[key]) return C[key];
  var g = C[v].g.map(function (r) { return r.split(''); }), a = w === 'A', f = a ? 'c' : 'o', ln = a ? 'l' : 'k'; function R(j, r) { g[j] = r.split(''); }
  if (look === 'back') g = g.map(function (r, j) { return r.map(function (c) { return c === '.' || c === 's' ? c : f; }); });
  else if (look !== 'open' && !(look === 'sing' && a && v === 's')) C[v].e.forEach(function (E, n) {
    var x = E[0], y = E[1], dx = v === 'f' && !n ? -1 : 0, i, j; function put(rows, d) { rows.forEach(function (r, j) { r.split('').forEach(function (c, i) { if (c !== '.') g[y + j][x + i + d] = c === 'L' ? ln : c; }); }); }
    if (look === 'half') { for (i = 0; i < E[2]; i++) g[y][x + i] = ln; return; }
    if (look === 'wide' || look === 'stare') { put(E[2] === 2 ? ['he', 'ke', 'ee'] : ['hee', 'eke', 'eee'], 0); return; }
    for (j = 0; j < 3; j++) for (i = 0; i < E[2]; i++) g[y + j][x + i] = f;
    if (look === 'happy' || look === 'sing') put(E[2] === 2 ? ['..', '.L', 'L.'] : ['....', '.LL.', 'L..L'], dx); else put(E[2] === 2 ? ['..', 'L.', '.L'] : ['....', 'L..L', '.LL.'], dx);
  });
  if (look === 'yawn' || look === 'happy' || look === 'sing' && !a) { if (v === 'f') { R(12, '.oowwkkkkkwwoo.'); R(13, '.oowwktttkwwoo.'.slice(0, 15)); if (look !== 'yawn') R(13, '.oowwwtttwwwoo.'); } else if (v === 'q') { R(12, '.wwkkkkwwooooo.'); R(13, '.wwwttwwwoooo..'); } else { R(10, '.wwwwwwoooooooo'); R(11, '.kkkkwwoooooso.'); R(12, '..ttwwwooooooo.'); } }
  if ((look === 'wide' || look === 'sing') && a) { if (v === 'f') { R(12, '.cccmkkkmccc.'); R(13, '..cccmkmccc..'); } else if (v === 'q') { R(12, '.mmkkmmccccc.'); R(13, '..mkkmccccc..'); } else { R(11, '.kkmccccccccc'); R(12, '.kkmcccccccc.'); } }
  return C[key] = g.map(function (r) { return r.join(''); });
}
/* four pigeons: a plain one, a fat barred one, a small white one, a pink-brown one */
var PIG = ['..nn.......', '.nnnn......', 'o.nnn......', '..nbbbb....', '..bbbbbbb..', '..bbwwwwbb.', '...bbwwwwbb', '....bbbb..b', '.....f.f...'];
var PIG2 = ['..nnn........', 'onnnnn.......', '..nnnbbb.....', '..bbbbbbbbb..', '.bbbbwwnwwnb.', '.bbbbwwnwwnbb', '.bbbbbbbbbb.n', '..bbbbbbbb...', '....f..f.....'];
var PIG3 = ['.........', '..nn.....', 'onnn.....', '..nbb....', '..bbbbb..', '..bwwwbb.', '...bbb.bb', '...f.f...', '...f.f...'];
var CATK = ['..cccccc.............', '.ccccccccccccccc.....', '.ccccccccccccccccc...', 'cccccccccccccccccc...', 'cccccccccccccccccc...', '.cccccc......ccccc...', '..cc.ccc.....cc..cc..'];
var CATR = ['cc................', '.cc...............', '..cc..............', '..ccccc...........', '..ccccccc.........', '..cccccccc........', '..ccccccccccc.....', '..cc.cccccccccc...', '..cc..ccccccccc...', '..cc...cccccccc...', '..cc....ccccccc...', '..ccc...cccccccccc'];
var TORN = (function () { var a = new Float32Array(256), r = rng(77), x = 0, p = 0, q, n, i; while (x < 256) { n = 3 + m_floor(r() * 9); q = (r() - 0.5) * 4; for (i = 0; i < n && x < 256; i++, x++) a[x] = p + (q - p) * i / n; p = q; } return a; })();
function torn(x) { var i = m_floor(x), f = x - i; return TORN[((i % 256) + 256) % 256] * (1 - f) + TORN[(((i + 1) % 256) + 256) % 256] * f; }
function chim(x, w, y, h, m, t) { zr(x, y, w, h, m); zr(x - 1, y, w + 2, 2, t); zr(x + 1, y - 3, 2, 3, t); zr(x + w - 3, y - 3, 2, 3, t); }
/* one big torn sheet: from y0(x) down to y1(x), bare fibre of uneven width along the tear */
function sheet(y0, y1, m, mt, sd, tq) { for (var x = 0; x < W; x++) { var a = m_max(0, m_round(y0(x))), b = m_round(y1(x) + torn((x + sd) * 0.6) * (tq || 1)), f = m_round(m_max(0, torn(x * 0.45 + sd + 90) * 1.7 + 0.3)); if (b - a < 1) continue; for (var y = a; y < b; y++) zs(x, y, m); for (y = b; y < b + f; y++) zs(x, y, mt); } }
var RCW = [[62, 50], [121, 45], [97, 41], [90, 45], [79, 50], [46, 44], [108, 36], [100, 27], [115, 53], [68, 50], [48, 33], [123, 53]]; /* neighbours' windows, in the order they light */
/* where each cat belongs in clear, cloudy, rain, snow, storm, windy: 30 = inside the attic, 50-100 = along the ridge, 116 = on the chimney */
var STAGE = [[62, 84], [54, 116], [30, 30], [54, 102], [30, 30], [54, 92], [54, 86], [62, 100], [66, 86], [54, 98], [61, 85], [60, 83]],
  /* clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning: neighbours lit, attic lamp, sash down */
  LITP = [0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1], LAMP = [0, 0, 1, 0.85, 0, 0, 0, 0.9, 0.85, 0, 0.8, 0], SHUT = [0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0], RBW = ['#a884f0', '#58a8f0', '#58cc94', '#fce060', '#ffa848', '#f8606c'];
/* dusk and night are pages of their own: number = weather + 12 (dusk) or + 24 (night). Ink's place, Biscuit's place, Ink's act, Biscuit's act (below 12: as by day), attic lamp, sash down, who is seen in the window, asleep (1 Ink, 2 Biscuit) */
var LATE = [
  [50, 92, 20, 20, 0.9, 0, 'read', 0], [54, 116, 20, 1, 0.85, 1, 'eat', 0], [30, 30, 30, 30, 1, 1, '', 0], [54, 102, 20, 3, 0.9, 1, 'cook', 0], [30, 30, 30, 30, 0, 1, '', 0], [54, 92, 5, 20, 0.8, 1, 'cook', 0],
  [94, 66, 22, 22, 0.9, 0, 'cook', 0], [54, 92, 20, 31, 0.9, 1, 'eat', 0], [30, 30, 30, 30, 0.9, 1, '', 0], [76, 98, 26, 9, 0.7, 1, 'look', 0], [60, 84, 28, 28, 0.85, 1, 'read', 0], [30, 83, 30, 11, 0, 0, '', 0],
  [59, 88, 21, 21, 0.75, 0, 'look', 0], [54, 116, 23, 1, 0.7, 1, 'read', 0], [30, 30, 30, 30, 0.45, 1, '', 3], [54, 102, 23, 3, 0.85, 1, 'eat', 0], [30, 30, 30, 30, 0, 1, '', 2], [54, 80, 28, 28, 0.75, 1, 'eat', 0],
  [54, 102, 23, 3, 0.6, 1, 'read', 0], [54, 102, 23, 3, 0.9, 1, '', 0], [30, 30, 30, 30, 0.7, 1, '', 2], [30, 98, 30, 27, 0.7, 1, '', 0], [30, 30, 30, 30, 0.85, 1, '', 0], [30, 30, 30, 30, 0, 0, '', 0]],
  /* where the lower edge of a lid of cloud hangs at dusk and at night (0: none) */
  LIDY = [0, 39, 30, 0, 0, 0, 0, 0, 33, 35, 32, 21, 0, 29, 23, 0, 0, 0, 0, 0, 25, 24, 30, 21],
  /* is the sun or the moon out? */
  DISC = [1, 0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 1, 1, 0, 0, 0, 0],
  /* how strongly cut edges catch the light from behind, dusk and night; the same for light and long shadows on the tiles */
  EDGE = [[1, 0.8], [0.45, 0.25], [0.2, 0.15], [0.5, 0.7], [0.4, 0.2], [1, 0.7], [1, 0.75], [0.3, 0.25], [0.2, 0.15], [0.9, 0.3], [0.25, 0.15], [0.6, 0.25]], RAKE = [[1, 0.7], [0.15, 0], [0, 0], [0.12, 0.6], [0, 0], [0.8, 0.55], [0.9, 0.65], [0.1, 0.1], [0, 0], [0.75, 0], [0, 0], [0, 0]];
LATE.forEach(function (l, i) { STAGE.push([l[0], l[1]]); LAMP.push(l[4]); SHUT.push(l[5]); });
function acts(p, n) { return p < 12 ? p : LATE[p - 12][2 + n]; }
/* colours of dusk and night. s sky, g light, b furthest paper, m middle, k nearest, plus single papers; the sheets between are cut from b-m-k by their depth */
var EVE = {
  clear: [{ s: '#ee7c40', g: '#ffe4a0', b: '#d06a48', m: '#94384a', k: '#1a0a24', moon: '#fff4b0', su2: '#ffc058', mo2: '#ffb868', smk: '#f8b078' }, { s: '#141c54', g: '#4458ac', b: '#26347a', m: '#1a2258', k: '#0a0b26', moon: '#fff6d8', mk: '#dccca4', mo2: '#34427e', smk: '#4c5890' }],
  partly: [{ s: '#58a89c', g: '#ffe8a4', b: '#8c947c', m: '#605868', k: '#14162e', moon: '#fff2a0', su2: '#ffd268', mo2: '#f0d890', smk: '#d8c8a0', pc1: '#7c7890', pc2: '#ffa070' }, { s: '#0e3458', g: '#4084a8', b: '#1e4c70', m: '#13304c', k: '#07101f', moon: '#f0f8ff', mk: '#b8cce0', mo2: '#285878', smk: '#487090', pc1: '#34587c', pc2: '#b4d0e4' }],
  windy: [{ s: '#a82a3c', g: '#ffa04c', b: '#b03c3c', m: '#8a2848', k: '#1a0a22', moon: '#ffd874', su2: '#ff9c44', mo2: '#e86c40', smk: '#e08058', wc1: '#761f3c', wc2: '#ffb456' }, { s: '#0a3038', g: '#2c7878', b: '#174850', m: '#0e2e38', k: '#050f16', moon: '#ecfff4', mk: '#b4d4c8', mo2: '#1c5054', smk: '#4c8084', wc1: '#1e4c54', wc2: '#8cc4c0' }],
  cloudy: [{ s: '#eccc88', g: '#fff0b8', b: '#7c8a98', m: '#465468', k: '#131a2c', sh1: '#566a82', sh2: '#465a74', fib: '#d8c08c', smk: '#8c98a4' }, { s: '#6c563c', g: '#c49458', b: '#48424a', m: '#302c38', k: '#0e0c14', sh1: '#2c2b33', sh2: '#24232b', fib: '#907050', smk: '#545058' }],
  fog: [{ s: '#d4ac8c', g: '#ffe0b4', b: '#c49c84', m: '#8c6a70', k: '#30223c', moon: '#ffe2b8', su2: '#ffe2b8', mo2: '#f0c8a0', smk: '#e4c0a0' }, { s: '#4a433f', g: '#b48c54', b: '#5c524c', m: '#40383c', k: '#16121c', moon: '#8c7c68', mk: '#847460', mo2: '#645850', smk: '#786c60' }],
  rain: [{ s: '#34687c', g: '#68acb8', b: '#38687c', m: '#28526a', k: '#0b1628', sh1: '#1e3c4e', fib: '#3c6474', smk: '#4c7484' }, { s: '#2c5090', g: '#84b4e4', b: '#34568c', m: '#223a62', k: '#080f20', sh1: '#1a2c50', fib: '#486898', smk: '#405478' }],
  downpour: [{ s: '#347060', g: '#549480', b: '#386c5e', m: '#285048', k: '#081214', sh1: '#13282a', fib: '#28483f', smk: '#38544c' }, { s: '#246058', g: '#68b8a4', b: '#2c645c', m: '#1c4440', k: '#071214', sh1: '#143230', fib: '#2c5850', smk: '#305450' }],
  hail: [{ s: '#e47a3a', g: '#ffd88c', b: '#86545a', m: '#48364e', k: '#151328', sh1: '#3a4260', fib: '#ec9860', moon: '#fff0a8', su2: '#ffbc58', mo2: '#f8a45c', smk: '#84606c' }, { s: '#303a5c', g: '#8498c8', b: '#343e62', m: '#222a48', k: '#0c1020', sh1: '#1a1f36', fib: '#6c7ca8', smk: '#485474' }],
  sleet: [{ s: '#848c92', g: '#b4b8b4', b: '#6e747a', m: '#484b54', k: '#191a21', sh1: '#565c64', fib: '#8c9294', smk: '#868c90' }, { s: '#463e36', g: '#8c7c68', b: '#4c453e', m: '#353031', k: '#141216', sh1: '#2e2a29', fib: '#5c5248', smk: '#48423e' }],
  snow: [{ s: '#325698', g: '#a8ccf0', b: '#4a70ac', m: '#34508c', k: '#10183a', smk: '#7c9ccc', sn1: '#e2eeff', sn2: '#98b4e8', sn3: '#5c7cc0', snb: '#dceaff', sns: '#88a4dc' }, { s: '#262c74', g: '#7c8ce0', b: '#38409a', m: '#262c68', k: '#0d0f2c', moon: '#fffaf0', mk: '#d0cce0', mo2: '#4c58ac', smk: '#6c78bc', sn1: '#b8c4f8', sn2: '#6e7ed0', sn3: '#424ea0', snb: '#c4d0fc', sns: '#7484d4' }],
  lightning: [{ s: '#c8564c', g: '#ffb488', b: '#94444c', m: '#5c3244', k: '#0e0812', sh1: '#38202e', fib: '#b86458', smk: '#4c3440' }, { s: '#7440a4', g: '#f0b4f4', b: '#643a90', m: '#462c6c', k: '#160e28', sh1: '#402668', fib: '#a878c8', smk: '#684684' }],
  storm: [{ s: '#6c7038', g: '#c4b860', b: '#5e6840', m: '#464e3a', k: '#0c1111', sh1: '#2c3430', sh2: '#1c2422', fib: '#7c8058', smk: '#48503c' }, { s: '#2c6c64', g: '#7cccbc', b: '#2c5854', m: '#1c3c3a', k: '#070f11', sh1: '#142a2c', sh2: '#091418', fib: '#407068', smk: '#203838' }] },
  CUTS = { r0: 0.1, r1: 0.3, r2: 0.48, r3: 0.64, dr: 0.7, ch: 0.76, dw: 0.84, r4: 0.86, vn: 0.96 };
var ROOM = ['io', 'is', 'iw', 'ik', 'iep', 'cin', 'cin2', 'cim', 'cil', 'nos'];
function hx(c) { c = typeof c === 'string' ? C(c) : c; return '#' + [0, 1, 2].map(function (i) { return (256 + m_round(clamp(c[i], 0, 255))).toString(16).slice(1); }).join(''); }
/* writes the evening and night colours into the palettes; the day colours stay untouched */
function late(def) {
  WXN.forEach(function (w, n) {
    var E = EVE[w], pal = n ? def.pal[w] : null, own = {};
    function get(nm) { var m = pal && pal[nm] || def.mats[nm]; return pal && pal[nm] ? m : [m[1], m[2], m[3]]; }
    function put(nm, h, col) { own[nm] = own[nm] || get(nm).slice(); own[nm][h] = hx(col); }
    [1, 2].forEach(function (h) {
      var e = E[h - 1], nm, u; function cut(t) { return t < 0.5 ? mix(e.b, e.m, t * 2) : mix(e.m, e.k, t * 2 - 1); }
      put('sky', h, e.s); for (nm in CUTS) put(nm, h, cut(CUTS[nm]));
      u = h === 1 ? 1 : 0.75; put('ct', h, mix(cut(0.62), e.g, h === 1 ? 0.3 : 0.38)); put('dt', h, mix(cut(0.6), e.g, h === 1 ? 0.34 : 0.45)); put('tl', h, mix(cut(0.8), e.g, 0.16 * u)); put('wof', h, mix(cut(0.42), e.k, 0.35)); put('rin', h, mix(e.k, cut(0.5), 0.25)); put('gls', h, mix(cut(0.6), e.g, 0.35));
      if (n !== 11) { put('cat', h, mix(h === 1 ? '#22102c' : '#140c2e', e.k, 0.4)); put('cam', h, mix(h === 1 ? '#5c3850' : '#40305c', e.k, 0.2)); put('ear', h, h === 1 ? '#84465c' : '#5c3c70'); put('fo', h, mix(h === 1 ? '#c8602c' : '#9c5840', e.m, 0.22)); put('fs', h, mix(h === 1 ? '#74281c' : '#54283a', e.k, 0.2)); put('fw', h, mix(h === 1 ? '#f8d0a4' : '#c4b8d0', e.m, 0.18)); put('ts', h, own.fs[h]); put('tw', h, own.fw[h]); }
      ['cur', 'bx', 'fl1', 'fl2', 'lf', 'tin', 'tn2', 'frm', 'pt1', 'pt2', 'um1', 'um3', 'bo1', 'bo2', 'bo3'].forEach(function (q) { if (def.mats[q]) put(q, h, mix(get(q)[h], e.k, h === 1 ? 0.42 : 0.38)); });
      for (nm in e) if (nm.length > 1) put(nm, h, e[nm]);
      if (e.sh1) { put('ldc', h, e.sh1); put('ldf', h, e.fib); } put('wt1', h, mix(cut(0.62), e.g, 0.12)); put('wt2', h, mix(cut(0.3), e.g, 0.55));
      if (n !== 4) ROOM.forEach(function (q) { var m = def.mats[q]; if (!m[4].lm) m[4].lm = [m[1], m[2], m[3]]; put(q, h, mix(m[4].lm[h], e.k, 0.6)); });
      if (!e.mk) put('mk', h, e.moon || mix(e.s, e.g, 0.7)); if (!e.moon) { put('moon', h, mix(e.s, e.g, 0.75)); put('mo2', h, mix(e.s, e.g, 0.4)); }
      if (!e.su2) put('su2', h, e.moon || mix(e.s, e.g, 0.75));
    });
    if (n === 4) [['um1', '#ffb42e'], ['um3', '#f0607c'], ['pp', '#6c4474']].forEach(function (u) { own[u[0]] = [u[1], hx(mix(u[1], E[0].k, 0.45)), hx(mix(u[1], E[1].k, 0.6))]; });
    if (n === 9) { put('pt1', 2, '#54445c'); put('pt2', 2, '#74607c'); }
    if (n === 10) { put('sl1', 1, '#c4ccd0'); put('sl2', 1, '#8a9298'); }
    put('su2', 0, get('moon')[0]); put('mk', 0, get('moon')[0]); /* by day a plain sun; only the moon has spots */
    if (pal) for (var a in own) pal[a] = own[a]; else S0 = own;
  });
  for (var a in S0) { def.mats[a][1] = S0[a][0]; def.mats[a][2] = S0[a][1]; def.mats[a][3] = S0[a][2]; }
  /* where the light stands: low in the houses at dusk, high at night */
  [[74, 41, 80, 24], [84, 44, 80, 34], [76, 50, 76, 50], [80, 50, 78, 32], [94, 46, 94, 44], [74, 46, 80, 24], [74, 43, 80, 24], [74, 36, 72, 40], [70, 52, 70, 52], [66, 45, 60, 34], [84, 50, 84, 50], [80, 52, 80, 54]].forEach(function (p, n) { var g = def.gl[WXN[n]], e = EVE[WXN[n]]; g.x = [g.x, p[0], p[2]]; g.y = [g.y, p[1], p[3]]; g.c = [g.c[0], e[0].g, e[1].g]; g.s = [g.s[0], [0.95, 0.9, 0.7, 0.85, 0.85, 0.9, 0.95, 0.85, 0.6, 0.95, 0.6, 0.85][n], [0.75, 0.85, 0.85, 0.8, 0.85, 0.75, 0.8, 0.8, 0.85, 0.65, 0.6, 0.9][n]]; });
  return def;
}
var S0 = null;
/* a cat's state: pg the weather it is acting in, d how long it has known of a new one, go under way, m getting up, n settling, h height above the ridge, v pace, t time since it settled */
function A0(a, p) { a.pg = p; a.d = a.m = a.n = a.h = a.v = 0; a.t = 9; }
var CATJ = ['..........................', '......cccccccccccccc......', '....cccccccccccccccc......', '..cccccccccccccccccc......', '.ccccccccccccccccccc......', '.ccccccccccccccccccc......', 'cccccccc..ccccccccccc.....', 'ccc.cccc....cccccccccccc..', 'cc...ccc......ccccccccccc.', 'cc....cc........cccc..ccc.', '................ccc.......'];
/* pigeon on the wing, facing left: wing up, level, down, level; then braking to land, crouching to leave */
var PF = [['.......ww.....', '......wwww....', '......wwww....', '.nn...wwwww...', 'onnn..wwwwb...', '.nnbbbbwwbbb..', '...bbbbbbbbbb.', '....bbbbb..bbb'], ['..............', '..............', '..............', '.nn...........', 'onnn.wwwwwww..', '.nnbbbwwwwwwww', '...bbbbbbbbbb.', '....bbbbb..bbb'], ['..............', '..............', '..............', '.nn...........', 'onnn..........', '.nnbbbbbbbbb..', '...bbwwwwbbbb.', '....wwwww..bbb', '.....wwww.....', '.....www......', '......w.......']],
  PFB = ['..w.......w...', '..ww.....www..', '..www.nn.www..', '...wwonnwwww..', '....wwbbwww...', '.....wbbbw....', '.....bbbb.....', '.....bbbbb....', '....f.fbbbb...', '....f.f..bb...'], PFC = ['...........', '...........', '...........', '.nn...ww...', 'onnn.wwwww.', '.nnbbwwwwbb', '..bbbbbbbbb', '...bbbbb..b', '....f.f....'], PECK = ['...........', '...........', '...........', '..bbbbb....', '.nbbbbbbb..', 'nnnbwwwwbb.', 'nnnbbwwwwbb', '.o..bbbb..b', '.....f.f...'],
  SF = [['....ww...', '....ww...', '.n..ww...', 'onbbbbb..', '...bb..b.'], ['.........', '.........', '.n..www..', 'onbbbwwww', '...bb..b.'], ['.........', '.........', '.n.......', 'onbbbbb..', '...ww..b.', '...ww....', '....w....']], SFB = ['.w....w..', '.ww..ww..', '..wnnww..', '...obb...', '...bbb...', '...f.bb..'];
function flap(t) { return [0, 1, 2, 1][m_floor(t * 10) & 3]; } /* 2.5 beats a second */
function ridgeY(x) { return x < 44 ? 56 + (44 - x) * 0.12 : x > 108 ? 51 + (x - 108) * 0.9 : 51 + m_max(0, (50 - x) * 0.85); }
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows */
var SKYMASK = null;
function FRONT(S, M, w3, T) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'rooftopcats', x0: 0, x1: 128, y1: 46, top: 1, base: 26, ground: 42, size: 'wide', free: [46, 112], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.W1[11], 0, 0.8), T); if (!f.on) return; if (!SKYMASK) SKYMASK = new Uint8Array(128 * 64); for (y = 0, j = 0; y < 46; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = B[i] === M.sky ? 1 : 0;
  c = [['#46347c', '#3c245c', '#160f34'], ['#6450a4', '#58387c', '#1e1540'], ['#7c68b8', '#7c4c90', '#2c2058'], ['#9c84c8', '#b0689c', '#4c3c7c'], ['#c4acdc', '#e89cac', '#8470ac']].map(function (t) { return m3(t, w3); }); STORMF.draw(f, fb, 128, 64, w3, [m3(['#7858b4', '#7c4c94', '#34205f'], w3)], c, SKYMASK); }
world(late({
  id: 'rooftopcats', noBank: true, ownWx: true, ud: 5.2, name: 'Rooftop Cats', how: 'Two cats sun themselves before an enormous disc; wind brings leaves, a kite and a wild chase; sun pools to follow, fog to prowl in, spouts, hailstones, slush and far lightning each get their own page; on grey days one stalks pigeons, in rain they watch from a lit attic window, snow brings paw prints and a snow-cat, a storm leaves one candle and two pairs of eyes',
  mats: { sky: [0, '#ffe8de', '#ffb48c', '#5a3a94'], mo2: [0.2, '#ffe0b0', '#ffcc98', '#7c589c', { g: 0.2, ns: 1, nc: 1 }], moon: [0.4, '#fff2bc', '#fff0b4', '#fff0b8', { g: 0, nc: 1 }], mk: [0.4, '#fbdc9c', '#ffe0a0', '#f4d898', { g: 0, nc: 1 }],
    sh1: [0.6, '#a6b8d8', '#b898b8', '#3a4880', { g: 0.35, nr: 1 }], sh2: [0.7, '#98acd0', '#9c80ac', '#303c70', { g: 0.2, nr: 1 }], fib: [0.7, '#e4ecf8', '#dcc0d0', '#5c6ca8', { g: 0, nr: 1, ns: 1 }],
    r0: [0.9, '#ffd4c4', '#f89c84', '#54368c'], r1: [1, '#ffc4b0', '#ee8878', '#4c3084'], r2: [2, '#fba08c', '#cc6474', '#40287a'], smk: [2.6, '#fff0ea', '#ffc8b0', '#8468b4', { g: 0, nc: 1 }], r3: [3, '#ee7c70', '#a84a72', '#352068'], ch: [3, '#d8646c', '#924068', '#2f1c60'], ct: [3, '#fcb09c', '#d07484', '#58389a'], win: [3, '#ffe28c', '#ffe08a', '#ffd268', { e: 1 }], wof: [3, '#ffc4ac', '#d8808c', '#54388c', { g: 0, ns: 1, nr: 1 }], vn: [3.1, '#a44c74', '#6c2c5c', '#22124c', { g: 0, nr: 1, nc: 1 }],
    dw: [3.5, '#c0587c', '#94406c', '#5c2858', { g: 0 }], dr: [3.55, '#e8686c', '#b84868', '#803460', { g: 0 }], dt: [3.56, '#ffb8a0', '#e88c8c', '#bc6484', { g: 0 }], rin: [3.6, '#a05878', '#6c3862', '#2c1c50', { g: 0, nr: 1, nc: 1, lm: ['#ffd078', '#ffcc70', '#ffc462'] }], cur: [3.65, '#4ca8b0', '#4c8c98', '#387c94', { g: 0, nr: 1, ns: 1, nc: 1 }], cin: [3.8, '#5a3070', '#4c2260', '#38184c', { g: 0, ns: 1, nc: 1, nr: 1 }], cin2: [3.8, '#8c3c74', '#783264', '#602856', { g: 0, ns: 1, nc: 1, nr: 1 }], slt: [5, '#2c2c34', '#3c4424', '#486424', { g: 0, nc: 1, nr: 1 }], slj: [3.8, '#2c2430', '#3c4424', '#486424', { g: 0, ns: 1, nc: 1, nr: 1 }], ear: [5, '#a86c98', '#94587c', '#6c3c78', { g: 0, nc: 1, nr: 1 }], lid: [5, '#d8b8e8', '#d0a8d8', '#a888cc', { g: 0, nc: 1, nr: 1 }], bep: [5, '#ffb098', '#f49c88', '#e09888', { g: 0, nc: 1, nr: 1 }], cil: [3.8, '#d8b8e8', '#d0a8d8', '#b494d4', { g: 0, ns: 1, nc: 1, nr: 1 }], iep: [3.8, '#ffa488', '#f09480', '#e08c7c', { g: 0, ns: 1, nc: 1, nr: 1 }], cam: [5, '#80508e', '#6c4078', '#40286c', { g: 0, nc: 1, nr: 1 }], cak: [5, '#2c1440', '#241038', '#1c0c30', { g: 0, nc: 1, nr: 1 }], fye: [5, '#e0fc68', '#e4f868', '#dcf860', { e: 1 }], bo1: [5.3, '#ffd45c', '#f8bc58', '#e8a850', { g: 0, nc: 1, nr: 1 }], bo2: [5.3, '#f0506c', '#dc4c64', '#c84860', { g: 0, nc: 1, nr: 1 }], bo3: [5.3, '#e8983c', '#d48440', '#b87040', { g: 0, nc: 1, nr: 1 }], tin: [4.2, '#a8b4c8', '#a088a4', '#4c5484', { g: 0, nc: 1 }], tn2: [4.2, '#d8e0ec', '#d0b4c4', '#7c84b4', { g: 0, nc: 1, nr: 1 }], wt1: [4.4, '#5c9ca4', '#546c8c', '#24505c', { g: 0, nc: 1, nr: 1 }], wt2: [5.02, '#d4f0f0', '#b8c4dc', '#78b0b8', { g: 0, nc: 1, nr: 1, ns: 1 }], hal: [5.15, '#ffffff', '#fff4f0', '#e8f4ff', { g: 0, nc: 1, nr: 1 }], ha2: [5.15, '#a8bce0', '#c0a8c8', '#8ca4dc', { g: 0, nc: 1, nr: 1 }], pt1: [5.2, '#d87048', '#c06048', '#a85448', { g: 0, nc: 1 }], pt2: [5.2, '#f09868', '#dc8460', '#c87460', { g: 0, nc: 1 }], sl1: [4.3, '#e4e4ec', '#dcc8d0', '#a4a8c4', { g: 0, nc: 1, nr: 1 }], sl2: [4.3, '#a8a8bc', '#a48c9c', '#6c7090', { g: 0, nc: 1, nr: 1 }], ice: [3.95, '#e8f8ff', '#e4e0f0', '#a8c8ec', { g: 0, nc: 1, nr: 1, ns: 1 }], pc1: [0.6, '#ffffff', '#fff0e4', '#a4b4e4', { g: 0.1, nc: 1, nr: 1 }], pc2: [0.6, '#c0d4f0', '#e4b8c0', '#7080c0', { g: 0, nc: 1, nr: 1 }], cim: [3.8, '#744c8a', '#663c78', '#54346c', { g: 0, ns: 1, nc: 1, nr: 1 }], cik: [3.8, '#28123c', '#201034', '#180a28', { g: 0, ns: 1, nc: 1, nr: 1 }], cey: [3.8, '#e0fc68', '#e4f868', '#dcf860', { e: 1 }], nos: [3.8, '#ff8c8c', '#f88080', '#e87878', { g: 0, ns: 1, nr: 1 }], gls: [3.61, '#c48098', '#9c6484', '#48407c', { g: 0, nr: 1, ns: 1, nc: 1 }], bx: [4.02, '#3c98a0', '#38748c', '#285474', { g: 0, nr: 1, nc: 1 }], fl1: [4.03, '#ff5c78', '#f05070', '#b04474', { g: 0, nr: 1, ns: 1 }], fl2: [4.03, '#ffd860', '#ffc860', '#c09068', { g: 0, nr: 1, ns: 1 }], lf: [4.03, '#58b088', '#48887c', '#306c6c', { g: 0, nr: 1, ns: 1 }], cnd: [3.92, '#fff4e0', '#ffeed0', '#ffe8c4', { e: 1 }], flm: [3.93, '#ffc040', '#ffc040', '#ffb838', { e: 1 }], frm: [3.9, '#fff0dc', '#ffd8b8', '#b88098', { g: 0, ns: 1, nc: 1, nr: 1 }],
    r4: [4, '#e06464', '#8c4070', '#3c2676'], tl: [4, '#ee827a', '#a05482', '#4c3488'], sn1: [4.1, '#ffffff', '#ffe4e4', '#c8d4fc', { g: 0, nr: 1, nc: 1 }], sn2: [4.1, '#d0dcf8', '#dcb8d4', '#98a8e8', { g: 0, nr: 1, nc: 1 }], sn3: [4.1, '#8ca4e0', '#a884c0', '#6070c0', { g: 0, nr: 1, nc: 1 }], snb: [4.5, '#ffffff', '#ffeeec', '#dce6ff', { g: 0, nr: 1, nc: 1 }], sns: [4.5, '#ccd8f6', '#e0bcd8', '#a0b0ec', { g: 0, nr: 1, nc: 1 }], scf: [4.6, '#f04c5c', '#e04058', '#e84c60', { g: 0, nr: 1, nc: 1 }], sc2: [4.6, '#ffc040', '#ffb840', '#ffb040', { g: 0, nr: 1, nc: 1 }], coal: [4.6, '#4a2c60', '#401c50', '#281448', { g: 0, nr: 1, nc: 1 }],
    pg1: [4.8, '#fafaff', '#ffe8e4', '#c0c8ec', { g: 0, nr: 1 }], pg2: [4.8, '#c8d0ea', '#d8b4cc', '#8c98d0', { g: 0, nr: 1 }], pg3: [4.8, '#d8a0a4', '#c08c98', '#a07ca8', { g: 0, nr: 1 }], pg4: [4.8, '#a45c70', '#8c4c68', '#744c84', { g: 0, nr: 1 }], pgn: [4.8, '#5868a8', '#644c88', '#7080c4', { g: 0, nr: 1 }], pgf: [4.8, '#f07868', '#f07868', '#e07070', { g: 0, nr: 1 }],
    cat: [5, '#6a3a78', '#4a2058', '#1a0c40', { g: 0, nc: 1 }], fo: [5, '#f08a34', '#e87c38', '#d87c48', { g: 0, nc: 1 }], fs: [5, '#b04c28', '#983c30', '#94443c', { g: 0, nc: 1, nr: 1 }], fw: [5, '#fff8e8', '#ffeadc', '#f0dcd8', { g: 0, nc: 1, nr: 1 }], tw: [5, '#fff8e8', '#ffeadc', '#f0dcd8', { g: 0, nc: 1, nr: 1 }], ts: [5, '#b04c28', '#983c30', '#94443c', { g: 0, nc: 1, nr: 1 }], eha: [5, '#fff8e8', '#ffeadc', '#f0dcd8', { e: 1 }], ehb: [5, '#fff8e8', '#ffeadc', '#f0dcd8', { e: 1 }], fk: [5, '#5c2438', '#501c34', '#401830', { g: 0, nc: 1, nr: 1 }], fe: [5, '#68d8e8', '#68d4e4', '#70dcf0', { e: 1 }], nos5: [5, '#ff7c8c', '#f87484', '#f07888', { g: 0, nc: 1, nr: 1 }], io: [3.8, '#dc6c28', '#d06428', '#c05c2c', { g: 0, ns: 1, nc: 1, nr: 1 }], is: [3.8, '#983c24', '#8c3428', '#80302c', { g: 0, ns: 1, nc: 1, nr: 1 }], iw: [3.8, '#fff4e0', '#ffecd4', '#fce4cc', { g: 0, ns: 1, nc: 1, nr: 1 }], ik: [3.8, '#501c34', '#48182c', '#3c142c', { g: 0, ns: 1, nc: 1, nr: 1 }], iey: [3.8, '#70e0f0', '#70dcec', '#78e0f0', { e: 1 }], lf1: [5.05, '#ffa020', '#ffb038', '#f0a048', { g: 0, nc: 1, nr: 1 }], lf2: [5.05, '#e84838', '#e04038', '#d85860', { g: 0, nc: 1, nr: 1 }], lf3: [5.05, '#ffd040', '#ffd860', '#e8d078', { g: 0, nc: 1, nr: 1 }], pap: [5.06, '#ffffff', '#fff0e0', '#d8e4ff', { g: 0, nc: 1, nr: 1, ns: 1 }], ink: [5.06, '#a8b4c8', '#b0a0b0', '#8898c8', { g: 0, nc: 1, nr: 1, ns: 1 }], kt1: [2.7, '#e83848', '#e03848', '#e04860', { g: 0, nc: 1, nr: 1 }], kt2: [2.7, '#ff7868', '#ff7060', '#ff8088', { g: 0, nc: 1, nr: 1 }], ldc: [0.72, '#8c9cb4', '#566a82', '#2c2b33', { g: 0.15, nc: 1, nr: 1 }], ldf: [0.73, '#c8d4e4', '#d8c08c', '#6e5844', { g: 0, nc: 1, nr: 1, ns: 1 }], su2: [0.4, '#fff2bc', '#ffc058', '#fff0b8', { g: 0, nc: 1 }], wc1: [0.55, '#c0d4e0', '#761f3c', '#1e4c54', { g: 0.1, nc: 1, nr: 1 }], wc2: [0.55, '#ffffff', '#ffb456', '#8cc4c0', { g: 0, nc: 1, nr: 1 }], sil: [3.7, '#5c3428', '#4c2420', '#40201c', { g: 0, nc: 1, nr: 1, ns: 1 }], si2: [3.7, '#8c5838', '#7c4430', '#6c3c2c', { g: 0, nc: 1, nr: 1, ns: 1 }], stm: [3.7, '#fff4d8', '#fff0cc', '#ffe8c0', { g: 0, nc: 1, nr: 1, ns: 1 }], bwl: [3.82, '#5c9cc0', '#4c88b0', '#4078a4', { g: 0, nc: 1, nr: 1, ns: 1 }], bw5: [5.3, '#5c9cc0', '#3c6890', '#345c84', { g: 0, nc: 1, nr: 1 }], fsh: [5.3, '#f0c8a0', '#d89c70', '#a88890', { g: 0, nc: 1, nr: 1 }], nte: [5.3, '#ffe8a0', '#ffe8a0', '#ffe8a0', { e: 1 }], ow1: [4.7, '#8c6c50', '#5c4038', '#7c6474', { g: 0, nc: 1 }], ow2: [4.7, '#d8c0a0', '#a88468', '#c8b8c4', { g: 0, nc: 1, nr: 1 }], bat: [2.4, '#3c2440', '#3a1430', '#141430', { g: 0, nc: 1, nr: 1, ns: 1 }], str: [2.65, '#7c5c88', '#6c4070', '#7088c0', { g: 0, nc: 1, nr: 1, ns: 1 }], eye: [5.1, '#e4f870', '#e8f470', '#dcf070', { e: 1 }] },
  pal: {
    cloudy: { rin: ['#5c5c94', '#54427c', '#22285c'], gls: ['#94a8cc', '#947ca8', '#445490'], sky: ['#c2d2e8', '#dcb8c4', '#5c70a8'], mo2: ['#dde8f4', '#e4c4cc', '#6c80b4'], moon: ['#f8fbff', '#fbe4dc', '#c4d0ec'], mk: ['#e8f0fa', '#f2d4d0', '#aebce0'], r0: ['#a8bcdc', '#c09cbc', '#4c5e98'], r1: ['#8ea6d0', '#a484b0', '#404f8a'], r2: ['#8098c6', '#866ca2', '#34407a'], smk: ['#f0f5fb', '#e8ccd4', '#7484b8'], r3: ['#6c82ba', '#6e5894', '#2a3468'], ch: ['#b87898', '#805080', '#3c2c64'], ct: ['#e0acbc', '#b880a0', '#5c4c90'], wof: ['#c4d4ec', '#a488b4', '#465490'], vn: ['#4c5c98', '#443468', '#141c48'], r4: ['#7c80b8', '#6a5490', '#323c78'], tl: ['#9ca4d0', '#8a70a8', '#4a5698'], cat: ['#4c3474', '#3c1f56', '#120c34'] },
    rain: { moon: ['#dce8e4', '#d8b8bc', '#5c7898'], mk: ['#c8dcdc', '#c8a8b4', '#507098'], gls: ['#7890b0', '#74648c', '#344878'], sky: ['#a8c8d8', '#a08cb4', '#34507c'], mo2: ['#a8c8d8', '#a08cb4', '#34507c'], sh1: ['#8cb0c8', '#8878a8', '#28426c'], r0: ['#9cc0d2', '#947fac', '#304a76'], r1: ['#88b0c8', '#80709e', '#2a4470'], r2: ['#6898b8', '#665c90', '#223a64'], smk: ['#b8d4e0', '#b0a0c0', '#486890'], r3: ['#50809e', '#504a7e', '#1c3058'], ch: ['#8c6c90', '#64447a', '#2c2854'], ct: ['#bc98b0', '#947098', '#4c4c80'], wof: ['#6c9cb8', '#746898', '#2c4874'], vn: ['#38587c', '#342c5c', '#101c40'], r4: ['#4484a0', '#46507e', '#1e3c62'], tl: ['#78b8cc', '#707cac', '#3a6890'] },
    snow: { sky: ['#b4c8f4', '#c49ccc', '#3c4c9c'], mo2: ['#ffd4c0', '#ffb49c', '#6070bc'], moon: ['#ffa48c', '#ff8c7c', '#fff0d0'], mk: ['#ff9680', '#f87c74', '#f0dcb8'], r0: ['#b0bcec', '#b48cc4', '#384690'], r1: ['#a4aae0', '#a078b8', '#324088'], r2: ['#8c8ed0', '#8460a4', '#2b367a'], smk: ['#fffaf4', '#ffdcd4', '#94a0dc'], r3: ['#b8648c', '#8c4478', '#3c2a6c'], ch: ['#d45c68', '#a0405c', '#6c2c5c'], ct: ['#f09c94', '#d07078', '#a05070'], wof: ['#c8b8e8', '#a878b0', '#48489c'], vn: ['#6c4888', '#54306c', '#1c1c54'], r4: ['#b8648c', '#8c4478', '#3c3078'], cat: ['#5c3478', '#4a2060', '#241450'], rin: ['#805088', '#643c70', '#30245c'] },
    windy: { rin: ['#5c6c9c', '#6c3c6c', '#20285c'], gls: ['#a8dce8', '#c08090', '#4470a8'], sky: ['#a4dcec', '#ffb498', '#2860a4'], mo2: ['#fff0b8', '#ffd090', '#4c80bc'], moon: ['#fffbd8', '#fff4c0', '#fff8d8'], mk: ['#ffeeb0', '#ffe4a4', '#e8e4c8'], r0: ['#90cce0', '#ec947c', '#24549a'], r1: ['#78b8d4', '#d87874', '#204888'], r2: ['#5ca0c4', '#b46074', '#1c3c78'], smk: ['#ffffff', '#ffdcc8', '#84a8dc'], r3: ['#4c8cb4', '#8c4c74', '#1a3068'], ch: ['#e07058', '#a84860', '#3c2c60'], ct: ['#ffb490', '#e08880', '#6c5490'], wof: ['#c0e4ee', '#c88088', '#305c98'], vn: ['#3c5c90', '#5c2c5c', '#101c4c'], r4: ['#f08058', '#a84c64', '#2c3c7c'], tl: ['#ffa87c', '#c46c78', '#4460a0'], dw: ['#e0a070', '#a45c68', '#40386c'], dr: ['#e86050', '#b84458', '#542c60'], dt: ['#ffd0a0', '#f0a08c', '#8c6c9c'], cat: ['#5a3478', '#4a2058', '#140c3c'] },
    partly: { sky: ['#84c8f4', '#f4a4ac', '#30489c'], mo2: ['#fff0b4', '#ffd8a0', '#6478c4'], moon: ['#fffad0', '#fff4c4', '#fff4cc'], mk: ['#ffeca8', '#ffe4a8', '#ecdcac'], r0: ['#a8c4f0', '#d88cac', '#3c4c98'], r1: ['#a4a4e0', '#b870a0', '#343f88'], r2: ['#c084bc', '#985088', '#38327a'], smk: ['#ffffff', '#ffe0dc', '#8c9cdc'], r3: ['#d06080', '#94406c', '#342664'], ch: ['#cc5868', '#8c3c60', '#30205c'], ct: ['#ffb09c', '#d8808c', '#5c4890'], wof: ['#d8dcf8', '#c890b0', '#4c5098'], vn: ['#7c3c74', '#582858', '#181448'], r4: ['#ec7068', '#a04464', '#40306f'], tl: ['#ff9a88', '#b8607c', '#58488c'], rin: ['#6c5c94', '#603c68', '#28245c'], gls: ['#b8dcf4', '#c890a8', '#5468ac'] },
    fog: { sky: ['#eceeee', '#ecd0cc', '#5c6488'], mo2: ['#f6f4ec', '#f8dcd0', '#747ca0'], moon: ['#fffaec', '#ffe8d8', '#a8b0d0'], mk: ['#fbf4e4', '#fae0d0', '#9ca4c4'], r0: ['#b8c4d0', '#c0a0b4', '#3c4468'], r1: ['#a8b6c8', '#a88ca8', '#343c62'], r2: ['#98a8c0', '#94789c', '#2e365c'], smk: ['#f0f2f2', '#ecd4d0', '#747ca0'], r3: ['#8898b4', '#806890', '#2a3258'], ch: ['#b08c9c', '#885c80', '#3c3058'], ct: ['#d8bcc4', '#bc94a4', '#645c88'], wof: ['#b0bccc', '#ac90a8', '#444c74'], vn: ['#6c7898', '#5c4870', '#1c2448'], r4: ['#8490b0', '#74608c', '#2e3660'], tl: ['#a0acc4', '#8c78a0', '#444c78'], dr: ['#cc7480', '#ac5870', '#643458'], dw: ['#a86c88', '#844c70', '#482850'], dt: ['#f0c8bc', '#dca098', '#9c6c80'] },
    downpour: { mk: ['#84aca4', '#847890', '#244448'], fib: ['#8cb0b0', '#887c98', '#2c4c58'], sky: ['#78a4a0', '#7c7490', '#1c3c48'], mo2: ['#78a4a0', '#7c7490', '#1c3c48'], moon: ['#90b4ac', '#907c94', '#2c4c54'], sh1: ['#587c80', '#5c5474', '#142c38'], r0: ['#6c9898', '#706888', '#1c3844'], r1: ['#5c888c', '#605878', '#183440'], r2: ['#4c767c', '#50486c', '#142c38'], smk: ['#90b0ac', '#8c8098', '#345058'], r3: ['#3f6870', '#403c60', '#102834'], ch: ['#74606c', '#583c5c', '#282038'], ct: ['#a08c94', '#846880', '#48485c'], wof: ['#548088', '#605878', '#1c3c48'], vn: ['#2c4c58', '#2c2848', '#0c1824'], r4: ['#34707c', '#3c4870', '#143440'], tl: ['#6cacac', '#6474a0', '#2c5c68'], dr: ['#c8544c', '#a44454', '#6c2c40'], dw: ['#944458', '#74345c', '#44203c'], dt: ['#e89c84', '#cc7c78', '#94545c'], tin: ['#8cacb4', '#78789c', '#34545c'] },
    hail: { mk: ['#e8f4fa', '#f8dcd4', '#8ca4d8'], sky: ['#e4f0fa', '#f4d4d0', '#5878bc'], mo2: ['#e4f0fa', '#f4d4d0', '#5878bc'], moon: ['#ffffff', '#ffe8e0', '#a0b8e8'], sh1: ['#8898bc', '#8c7098', '#24346c'], fib: ['#c8d8ec', '#d0acbc', '#5470ac'], r0: ['#b4cce8', '#d0a4b8', '#405ca4'], r1: ['#94b0dc', '#a880a8', '#344c94'], r2: ['#7c94cc', '#886494', '#2a3c80'], smk: ['#f4faff', '#f4dcdc', '#8098d0'], r3: ['#6878b4', '#6c4c84', '#202e68'], ch: ['#a06088', '#7c4070', '#302458'], ct: ['#d8a0b8', '#b87c94', '#584c8c'], wof: ['#b8d0ec', '#a484ac', '#40589c'], vn: ['#40508c', '#482c64', '#101840'], r4: ['#6860a4', '#5c3c74', '#282c68'], tl: ['#8c88c8', '#7c5c94', '#404c90'], dr: ['#d0587c', '#a44468', '#602c60'], dw: ['#8c4c80', '#70386c', '#3c2454'], dt: ['#f8bcc8', '#d8909c', '#8c6498'], rin: ['#50588c', '#4c3868', '#1c2454'], gls: ['#c0dcf4', '#ac88ac', '#5070b0'] },
    sleet: { mk: ['#bcb8b8', '#bc9ca0', '#5c6488'], fib: ['#b4b4c0', '#ac949c', '#505878'], sky: ['#b0aeb4', '#b0949c', '#525c84'], mo2: ['#b0aeb4', '#b0949c', '#525c84'], moon: ['#c8c4c4', '#c8a8a8', '#687094'], sh1: ['#8c8c9c', '#846c80', '#343a5c'], r0: ['#a4a2ac', '#a08690', '#485074'], r1: ['#94909e', '#8c7080', '#3e4466'], r2: ['#887c8c', '#785c70', '#2c2c42'], smk: ['#d8d4d4', '#d0b8b8', '#6c6e84'], r3: ['#8c6c78', '#704c60', '#30283c'], ch: ['#905c60', '#70404c', '#382430'], ct: ['#bc9890', '#a07c7c', '#5c4c58'], wof: ['#a09aa4', '#907480', '#3c3c54'], vn: ['#544858', '#443040', '#181624'], r4: ['#94686c', '#74485c', '#38283c'], tl: ['#b08884', '#906470', '#54404f'], dr: ['#b05850', '#904450', '#5c2c3c'], dw: ['#8c5460', '#6c3c50', '#3c2434'], dt: ['#d8a890', '#bc8478', '#785460'] },
    lightning: { mk: ['#8060ac', '#7c5098', '#3a2664'], fib: ['#9078bc', '#80589c', '#382a64'], sky: ['#7858b4', '#7c4c94', '#34205f'], mo2: ['#7858b4', '#7c4c94', '#34205f'], moon: ['#8c6cb0', '#84549c', '#402c6c'], sh1: ['#6450a4', '#58387c', '#1e1540'], r0: ['#7c5cac', '#6c4480', '#281c58'], r1: ['#6c509f', '#5c3c74', '#20174a'], r2: ['#644a98', '#54366c', '#1c1440'], smk: ['#8068a8', '#74508c', '#34285f'], r3: ['#6048a0', '#503468', '#1a143e'], ch: ['#7c4c94', '#5c3464', '#241540'], ct: ['#a078bc', '#805490', '#40306c'], wof: ['#5c4890', '#503470', '#221848'], vn: ['#382868', '#2c1c48', '#0c0826'], dw: ['#8450a0', '#643c70', '#2c1c48'], dr: ['#9c58a4', '#7c4478', '#381f54'], dt: ['#d094cc', '#ac74a0', '#5c4080'], rin: ['#403070', '#342050', '#140e30'], cur: ['#5080a8', '#48587c', '#24305c'], gls: ['#8c78c0', '#7c5c94', '#3c3068'], frm: ['#c0a4d8', '#a07cac', '#5c4c84'], r4: ['#6c58ac', '#54386f', '#1e1846'], tl: ['#8c78c8', '#74548c', '#342a68'], bx: ['#44689c', '#3c4c70', '#1c2850'], fl1: ['#b0508c', '#944070', '#4c2450'], fl2: ['#bc9c78', '#a07860', '#544450'], lf: ['#48789c', '#44586c', '#203450'], tin: ['#7c70ac', '#644c80', '#281f58'], tn2: ['#a89ccc', '#8c74a0', '#4c4480'], cat: ['#180c30', '#160a28', '#060310'], fo: ['#24102c', '#200e24', '#0e0614'], ts: ['#140820', '#12061a', '#060308'], tw: ['#4c2c50', '#40243c', '#241430'], fs: ['#24102c', '#200e24', '#0e0614'], fw: ['#24102c', '#200e24', '#0e0614'], nos5: ['#24102c', '#200e24', '#0e0614'], bep: ['#24102c', '#200e24', '#0e0614'], cam: ['#180c30', '#160a28', '#060310'], ear: ['#180c30', '#160a28', '#060310'], lid: ['#180c30', '#160a28', '#060310'], slt: ['#2c1440', '#241038', '#1c0c30'], eha: ['#e0fc68', '#e4f868', '#dcf860'], ehb: ['#68d8e8', '#68d4e4', '#70dcf0'], fk: ['#0c0418', '#0c0414', '#040208'] },
    storm: { moon: ['#fff0c0', '#ffcc94', '#6ca0a8'], mk: ['#ffe4a8', '#f8bc88', '#5c90a0'], io: ['#cc6430', '#bc5630', '#a84c30'], is: ['#74302c', '#64242c', '#541c2c'], iw: ['#fff0dc', '#fce0c8', '#f0d0b8'], fl1: ['#b0587c', '#8c4468', '#4c2850'], fl2: ['#b89878', '#987458', '#544060'], bx: ['#486888', '#384c6c', '#182c50'], sky: ['#ffe4a8', '#ffb880', '#4c8098'], mo2: ['#ffe4a8', '#ffb880', '#4c8098'], sh1: ['#8486b4', '#6c5488', '#262c58'], sh2: ['#686ca0', '#543f74', '#1c2048'], fib: ['#c0b8d4', '#b88ca4', '#4c588c'], r0: ['#d8a8a0', '#b87078', '#34507c'], r1: ['#a07ca8', '#7c4c74', '#28386a'], r2: ['#7c649c', '#5c3c6c', '#202c5a'], smk: ['#b8a8c8', '#987898', '#40507c'], r3: ['#68588e', '#4a3264', '#1a224c'], ch: ['#745884', '#50305c', '#1e1c48'], ct: ['#a084a8', '#785080', '#383c70'], wof: ['#54487c', '#3c2858', '#141840'], vn: ['#483c70', '#30204c', '#0c1030'], dw: ['#745488', '#543868', '#2c2450'], dr: ['#806090', '#643c70', '#342858'], dt: ['#a888b0', '#84588c', '#504880'], rin: ['#584480', '#48306c', '#281e50'], cur: ['#7c5488', '#643c70', '#3c2858'], cin: ['#54387c', '#48286c', '#2c1a50'], cin2: ['#4c305c', '#3c204c', '#201038'], frm: ['#b498b8', '#987098', '#605888'], r4: ['#60689c', '#4c3c70', '#1e2c58'], tl: ['#8494bc', '#6c5c90', '#344c80'] }
  },
  gl: { clear: { x: 76, y: 28, r: 74, c: ['#ffffff', '#fff0b0', '#ffc09a'], s: [0.6, 0.75, 0.55] }, cloudy: { x: 76, y: 32, r: 74, c: ['#f8fcff', '#ffdcd0', '#90a8dc'], s: [0.45, 0.6, 0.5] }, rain: { x: 70, y: 44, r: 70, c: ['#d8e8ec', '#d8a8b8', '#6484a8'], s: [0.6, 0.6, 0.6] }, snow: { x: 76, y: 44, r: 76, c: ['#ffe4dc', '#ffb8a4', '#98a4f0'], s: [0.95, 0.9, 0.6] }, storm: { x: 94, y: 42, r: 66, c: ['#fff8d0', '#ffe098', '#8cd0c8'], s: [0.9, 0.9, 0.75] }, partly: { x: 76, y: 28, r: 80, c: ['#f4fcff', '#fff0c0', '#a8b8f0'], s: [0.5, 0.65, 0.5] }, fog: { x: 76, y: 26, r: 50, c: ['#fffdf4', '#fff0dc', '#b0b8d8'], s: [0.7, 0.6, 0.4] }, downpour: { x: 70, y: 50, r: 70, c: ['#c4dcd4', '#c0a0b0', '#4c8088'], s: [0.5, 0.5, 0.4] }, hail: { x: 40, y: 42, r: 76, c: ['#ffffff', '#ffeae0', '#a8c8f8'], s: [0.7, 0.7, 0.55] }, sleet: { x: 84, y: 46, r: 64, c: ['#e8dcd4', '#e0b8b0', '#686c88'], s: [0.55, 0.5, 0.45] }, lightning: { x: 80, y: 52, r: 72, c: ['#f08cb4', '#f07c94', '#984c98'], s: [0.8, 0.8, 0.65] }, windy: { x: 76, y: 30, r: 78, c: ['#ffffff', '#fff0b0', '#90c8f0'], s: [0.55, 0.7, 0.55] } },
  sh: [0.75, 1, 0.8],
  build: function (M) {
    var i, j, x; zr(0, 0, W, H, M.sky);
    /* the further city: always there, only its paper changes shade */
    [[45, 7, 28], [97, 8, 19], [107, 5, 29]].forEach(function (b) { zr(b[0], b[2], b[1], 50, M.r0); zp([[b[0] + b[1] / 2, b[2] - 6], [b[0] + b[1], b[2]], [b[0], b[2]]], M.r0); });
    [[42, 15, 38], [58, 15, 44], [87, 18, 38], [104, 14, 31], [116, 18, 34]].forEach(function (h) { zp([[h[0] + h[1] / 2, h[2]], [h[0] + h[1] + 1, h[2] + 6], [h[0] + h[1] + 1, 64], [h[0] - 1, 64], [h[0] - 1, h[2] + 6]], M.r1); });
    zr(73, 47, 16, 17, M.r1); zr(77, 43, 4, 5, M.r1);
    zp([[92, 47], [112, 40], [130, 40], [130, 64], [92, 64]], M.r2);
    chim(5, 8, 23, 36, M.ch, M.ct); chim(115, 11, 23, 36, M.ch, M.ct); zp([[-2, 50], [60, 50], [60, 64], [-2, 64]], M.r3); zp([[94, 48], [102, 41], [130, 41], [130, 64], [94, 64]], M.r3);
    /* the attic: a landmark in every page */
    zr(6, 39, 43, 24, M.dw); zp([[27.5, 16], [54, 41], [1, 41]], M.dr); zp([[27.5, 16], [55, 42], [50, 42], [27.5, 21], [5, 42], [0, 42]], M.dt);
    for (j = 30; j < 57; j++) { x = j < 39 ? m_round(17 * m_sqrt(1 - m_pow((39 - j) / 9.6, 2))) : 17; zr(26 - x, j, 2 * x + 3, 1, M.dt); zr(27 - x, j, 2 * x + 1, 1, M.rin); }
    zh(ridgeY, M.r4);
    for (j = 0; j < 4; j++) for (i = 0; i < 18; i++) { x = 42 + i * 5 + (j % 2) * 2.5; zr(x, 54 + j * 3, 3, 1, M.tl); } for (i = 0; i < 12; i++) zr(50 + i * 5, 50, 4, 2, M.tl);
  },
  init: function (S) {
    var k = S.k0, p = S.wi, i, late0 = k.el < 0.12 - 0.2 ? 2 : k.el < 0.42 ? 1 : 0; S.H = late0; S.wp = p; p = S.pg = p + 12 * late0; S.cy = 0; S.sm = 0; S.va = 0; S.pt = 7; S.pr = []; S.pile = k.snow ? 1 : 0; S.lt = S.wi === 4 ? 0 : p === 2 ? 5 : k.lights || LITP[p] ? 12 : 0; S.lid = late0 && S.wi !== 11 ? LIDY[S.pg - 12] : 0; S.wcl = late0 && S.wi === 5 ? 1 : 0; S.sA = S.sB = 0; S.pp = 0; S.owl = 0; S.bts = []; S.nts = []; S.wlk = 0; S.bwi = 0; S.pcx = 20; S.fp = 0; S.solo = false; S.hb = []; S.hp = S.wi === 9 ? 0.6 : 0; S.po = acts(p, 1) === 9 || acts(p, 1) === 27 ? 1 : -1; S.px = 94; S.py = 25; S.pv = 0; S.slu = S.wi === 10 ? 1 : 0; S.fla = 9; S.flh = 0; S.flx = 80; S.csa = S.wi === 3 ? 0.8 : S.wi === 10 ? 0.45 : 0; S.ux = S.wi === 4 ? 40 : 999; S.rn = 0;
    S.A = { q: STAGE[p][0], go: false, r: 1 }; S.B = { q: STAGE[p][1], go: false, r: 1 }; A0(S.A, p); A0(S.B, p); S.L = []; S.Gd = []; for (i = 0; i < 12; i++) { S.L.push(i === S.wi ? 1 : 0); S.Gd.push(i === S.wi ? 1 : 0); } S.P = S.L.slice(); S.G = S.L.slice(); S.bt8 = S.wi === 8 ? 0 : 9; S.vv = 0; S.fdx = 0; S.fb = 0; S.pf = 0; S.pl = true; S.lm = LAMP[p]; S.cd = S.wi === 4 ? 1 : 0; S.sb = SHUT[p] ? 56 : 46; S.sc = S.wi === 3 ? 24 : 0; S.sr = 0; S.st3 = 0; S.rbt = -1; S.wasWet = false; S.dn = p === 11 || k.rain && !late0 || late0 && !DISC[S.pg - 12] ? 1 : 0;
    S.pg4 = []; for (i = 0; i < 4; i++) S.pg4.push({ s: S.wi === 2 && late0 < 2 || S.wi === 1 && i < 3 ? 2 : 0, t: 0 }); for (i = 0; k.snow && i < 9; i++) S.pr.push([48 + i * 5, 56 + (i % 2), 0]);
    S.lv = []; S.gp = 30; S.ky = p === 5 ? 0 : 60; S.kt = 0; S.nx = S.wi === 5 ? 64 : 999; S.wt = 0; for (i = 0; S.wi === 5 && i < 18; i++) S.lv.push({ x: rR(-8, 128), y: rR(12, 48), c: i % 3, ph: rR(0, 6), t: 0 });
  },
  dyn: function (k, S, M) {
    function inH(h, x, y) { return h && x >= h[0] - 1 && x < h[0] + 16 && y >= h[1] && y < h[1] + 17; }
    var skp = false, T = S.T, Q = S.W, oy = 0, SY = 0, P = S.P, G = S.G, clr = Q[0], cdy = Q[1], ra = Q[2], sno = Q[3], sto = Q[4], wdy = Q[5], dt = k.dt, i, j, x, y, u, q, c, t, i2, off = W3.strip, A = S.A, C2 = S.B, pg = S.wi, w3 = k.w3, dk = 1 - w3[0], HR = S.H, sh;
    /* the hour turns when the light has turned; half way back it does not flicker */
    HR = w3[2] > (HR === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (HR === 0 ? 0.4 : 0.6) ? 0 : 1; S.H = HR; sh = pg + 12 * HR; if (pg === 3 && HR && S.sc < 24 && !S.sr) sh = 3; /* a snow-cat once begun is finished */
    /* sky (Q), what falls (P: 3 to 12 s) and the ground (G: 5 to 18 s) each run on a clock of their own */
    for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.L[i] += clamp(q - S.L[i], -dt / 12, dt / 12); P[i] = smooth01(S.L[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); G[i] = smooth01(S.Gd[i], 0.3, 1); }
    /* oy lifts the cats onto the snow; R notes where a settled cat is and how high it jumps */
    function R(a, x, y) { if (!a.go) { a.h = y - 50; a.q = x + 4; } }
    function zo(x, y, w, h, m) { zr(x, m_round(y) + oy, w, h, m); }
    function sp(rows, m, x, y, flip) { x = m_round(x); y = m_round(y) + oy; for (var j = 0; j < rows.length; j++) for (var r = rows[j], n = r.length, i = 0; i < n; i++) { var ch = r.charAt(flip ? n - 1 - i : i); if (ch !== '.') { if (skp && (inH(S.hdB, x + i, y + j) || S.H && inH(S.hdA, x + i, y + j)) && DD[B[pI(clamp(x + i, 0, 127), clamp(y + j, 0, 63))]] === 5) continue; zs(x + i, y + j, typeof m === 'number' ? m : m[ch]); } } }
    function tail(x, y, a, cv, d, n, ph, m, am) { var f = m_sin(T * 0.8 + ph), fl = m_pow(m_max(0, m_sin(T * 0.45 + ph * 2)), 5) * m_sin(T * 5), X = x, Y = y; am = am || 1; Y += oy; for (var i = 0; i < n; i++) { var u = i / (n - 1); a += d * (cv + u * u * (0.12 + 0.2 * f + 0.2 * fl) * am); X += m_cos(a); Y += m_sin(a); zr(X, Y, 2, 2, m); } }
    var FB = { o: M.fo, s: M.fs, w: M.fw, n: M.nos5, k: M.fk, e: M.fe, h: M.ehb, p: M.bep, t: M.nos5 }, FI = { o: M.io, s: M.is, w: M.iw, n: M.nos, k: M.ik, e: M.iey, h: M.iw, p: M.iep, t: M.nos },
      FA = { c: M.cat, m: M.cam, n: M.nos5, k: M.cak, e: M.fye, h: M.eha, p: M.ear, l: M.lid, v: M.slt }, FJ = { c: M.cin, m: M.cim, n: M.nos, k: M.cik, e: M.cey, h: M.iw, p: M.cin2, l: M.cil, v: M.slj };
    var blA = (T + 1) % 5.3 < 0.22 ? 'shut' : 'open', blB = (T + 2.6) % 4.7 < 0.22 ? 'shut' : 'open';
    /* one head for each cat everywhere: view f, q, s; right = facing right; nothing drawn at or below bot */
    function head(w, v, look, x, y, right, mt, bot) { var g = catHead(w, v, look), n = g[0].length; mt = mt || (w === 'A' ? FA : FB); x = m_round(x); y = m_round(y) + oy; if (w === 'B' && mt !== FI) S.hdB = [x, y]; else if (w !== 'B' && mt !== FI) S.hdA = [x, y]; if (bot) bot += oy; for (var j = 0; j < g.length; j++) if (!bot || y + j < bot) for (var i = 0; i < n; i++) { var c = g[j].charAt(right ? n - 1 - i : i); if (c !== '.') { if (mt !== FI && (w === 'B' || S.H) && x + i >= 0 && x + i < W && y + j >= 0 && y + j < H) { var pq = pI(x + i, y + j), dq = DD[B[pq]]; if (dq > 5.04 && dq < 5.07) B[pq] = M.sky; } zs(x + i, y + j, mt[c]); } } }
    /* B's tail: fat, banded, slow, white tip */
    function bush(x, y, a, cv, n, am) { var i, u; y += oy; for (i = 0; i < n; i++) { u = i / (n - 1); a += cv + am * u * m_sin(T * 0.47 + 1.9); x += m_cos(a) * 1.5; y += m_sin(a) * 1.5; ze(x, y, i && i < n - 1 ? 1.7 : 1.1, i && i < n - 1 ? 1.7 : 1.1, i > n - 3 ? M.tw : i % 4 > 1 ? M.ts : M.fo); } }
    function walkA(x, y, flip, low) { R(A, x, y); var s = m_sin(x * 0.5) > 0 ? 0 : 1; x = m_round(x); y = m_round(y); if (low) tail(flip ? x + 16 : x + 3, y - 6, flip ? 0.25 : PI - 0.25, flip ? -0.03 : 0.03, 1, 12, 0, M.cat, 0.2); else tail(flip ? x + 16 : x + 3, y - 7, flip ? -0.5 : PI + 0.5, flip ? -0.09 : 0.09, 1, 17, 0, M.cat, flip ? -0.8 : 0.8); sp(AW, M.cat, x, y - 9 + s, flip); sp(AL[s], M.cat, x, y - 3, flip); head('A', 'q', blA, flip ? x - 5 : x + 13, y - 19 + s, !flip); }
    function walkB(x, y, flip, look) { R(C2, x, y); var s = m_sin(x * 0.8 + 1) > 0 ? 0 : 1; x = m_round(x); y = m_round(y); bush(flip ? x + 17 : x + 2, y - 5, flip ? -0.7 : PI + 0.7, flip ? -0.08 : 0.08, 7, 0.06); sp(BW, FB, x, y - 9 + s, flip); sp(BG[s], FB, x, y - 1, flip); head('B', 'q', look || blB, flip ? x - 3 : x + 8, y - 18 + s, !flip); }
    /* Ink creeping: belly and head low; leaping: stretched out, both facing right */
    function crouchA(x, y, flip) { R(A, x, y + 7); x = m_round(x); tail(flip ? x + 18 : x + 2, y + 5, flip ? -1.1 : PI + 1.1, flip ? -0.09 : 0.09, 1, 9, 0, M.cat, 0.6); sp(CATK, M.cat, x, y + 2, flip); head('A', 'q', 'stare', flip ? x - 4 : x + 12, y - 6, !flip); }
    function creepA(x, y) { R(A, x, y + 7); sp(CATK, M.cat, x, y + 2); head('A', 'q', 'stare', x + 12, y - 6, true); }
    function leapA(x, y, flip) { R(A, x, y + 12); x = m_round(x); y = m_round(y); tail(flip ? x + 23 : x + 1, y + 4, flip ? -0.2 : PI + 0.2, flip ? -0.09 : 0.09, 1, 14, 0, M.cat, 0.6); sp(CATJ, M.cat, x, y + 1, flip); head('A', 'q', 'open', flip ? x - 4 : x + 17, y - 7, !flip); }
    /* face on: d glances -1..1 by turning the head */
    function faceB(x, y, mt, d, look, body) { var j; x = m_round(x); y = m_round(y); for (j = 0; j < 6; j++) if (y + 9 + j < body) sp([BF[j]], mt, x, y + 9 + j); head('B', d ? 'q' : 'f', look, x + 1, y - 7, d > 0, mt, body); }
    function inkFace(x, y, d, look, mt, bot) { var j; x = m_round(x); y = m_round(y); for (j = 0; j < 5; j++) if (y + 14 + j < bot) sp([AF[j]], { c: mt.c, m: mt.m }, x, y + 14 + j); head('A', d ? 'q' : 'f', look, x, y, d > 0, mt, bot); }
    function faceA(x, y, d, look, wet) { inkFace(x, y, d, look, FA, 64); if (wet) for (var i = 0; i < 2; i++) zs(x + [-1, 13][i], y + 7 + m_round((T * 0.7 + i * 0.33) % 1 * 11), M.wt2); }
    function crouchB(x, y, right, look, ta, tc) { bush(right ? x + 2 : x + 17, y + 5, right ? PI - ta : ta, right ? -tc : tc, 7, 0.2); sp(BH, FB, x, y, right); head('B', 'q', look, right ? x + 7 : x - 3, y - 8, right); R(C2, x, y + 7); }
    function sitB(x, y, yawn, blink, d) { R(C2, x, y); bush(x + 14, y - 1, 0.1, 0.42, 7, 0.05); faceB(x, y - 14, FB, d || 0, yawn ? 'yawn' : blink ? 'shut' : 'open', 64); }
    function backB(x, y, look) { R(C2, x, y); bush(x + 14, y - 1, 0.2, 0.36, 8, 0.07); sp(BB, FB, x, y - 7); head('B', 'f', 'back', x + 1 + look, y - 21); }
    /* asleep face on, chin on paws, where there is little room */
    function restB(x, y, look) { bush(x + 3, y - 1, PI - 0.4, -0.3, 6, 0.05); sp(BF.slice(1), FB, x, y - 4); head('B', 'f', look, x + 1, y - 17 + (m_sin(T * 0.9) > 0 ? 1 : 0)); }
    /* asleep, chin on paws */
    function loafB(x, y, flip, look) { R(C2, x, y); var br = m_sin(T * 0.9 + 2) > 0 ? 0 : 1; x = m_round(x); bush(flip ? x + 1 : x + 19, y - 1, flip ? PI + 0.5 : -0.5, flip ? 0.25 : -0.25, 5, 0.05); sp(BLF, FB, flip ? x : x + 3, y - 7 - br, flip); if (br) sp([BLF[7]], FB, flip ? x : x + 3, y, flip); head('B', 'q', look || 'shut', flip ? x + 8 : x - 3, y - 14, flip); }
    S.csa = clamp(S.csa + dt * (pg === 3 ? 0.04 : pg === 10 ? (S.csa < 0.45 ? 0.04 : -0.05) : -0.08), 0, 1); k.sa = S.csa; S.pcx += dt * 5;
    /* gusts: a front crosses from the left every few seconds, with a lull between */
    S.gp += dt * 62; if (S.gp > 330) S.gp = -40; function gust(x) { u = (S.gp - x) / 34; return u < -1 || u > 2.4 ? 0 : u < 0 ? (1 + u) * (1 + u) : m_pow(1 - u / 2.4, 1.3); }

    /* the disc rises, dims or sets behind the roofs; never changes size */
    /* a rainbow stands opposite the sun: the disc stays down until it has faded */
    S.dn = clamp(S.dn + (HR && !DISC[pg + 12 * (HR - 1)] || !(HR && pg === 9) && (k.rain || pg === 11) || S.rbt >= 0 ? dt / (pg === 11 ? 3 : 10) : !HR && S.wasWet && (pg === 0 || pg === 5 || pg === 6) ? 0 : -dt / 10), 0, 1);
    /* by day it stands high; at dusk the sun sinks to the right until the roofs cut it in half; it goes under, and a smaller moon comes up further left */
    var hl0 = Q[9]; u = w3[2]; x = 76; q = 17; y = 28 + 3 * cdy + 7 * sno; if (u < 0.5) { t = w3[0]; x = 74 - 8 * hl0 + (2 + 8 * hl0) * t; y = y * t + (1 - t) * (41 - 4 * Q[7] + 2 * wdy + 4 * hl0); y += smooth01(u, 0, 0.5) * 36; } else { t = smooth01(u, 0.5, 1); x = 66 + 14 * t; y = 74 - 53 * t + 5 * sno + 8 * Q[7]; q = 13; }
    x = m_round(x); y = m_round(y + 46 * smooth01(S.dn, 0, 1)); if (y < 70 && !(u >= 0.5 && y > 66)) { ze(x, y, q + (u < 0.5 ? 5 : 3), q + (u < 0.5 ? 5 : 3), M.mo2); ze(x, y, q, q, M.moon); if (dk > 0.01 && u < 0.5) for (j = 1; j <= q; j++) { i = m_round(m_sqrt(m_max(0, q * q - j * j))); zr(x - i, y + j, 2 * i + 1, 1, M.su2); } c = q / 17; ze(x - 6 * c, y - 6 * c, 4 * c, 3 * c, M.mk); ze(x + 7 * c, y - c, 3 * c, 4 * c, M.mk); ze(x - 2 * c, y + 6 * c, 3 * c, 2 * c, M.mk); ze(x + 8 * c, y - 11 * c, 2 * c, 2 * c, M.mk); }
    if (!off) {
      if (cdy > 0.02) { u = (1 - smooth01(cdy, 0, 1)) * 34; q = S.cx * 0.35; sheet(function () { return 0; }, function (x) { return 17 - u - x * 0.1 + 1.6 * m_sin((x + q) * 0.03); }, M.sh1, M.fib, m_floor(q), 0.5); u *= 4; sheet(function (x) { x -= u; return 27 + 1.5 * m_sin(x * 0.05) - m_max(0, 4 * m_sin(clamp((x - 58) / 90, 0, 1) * PI)); }, function (x) { x -= u; return x < 58 ? 0 : 27.5 + 1.5 * m_sin(x * 0.05); }, M.sh2, M.fib, m_floor(q * 1.5) + 60, 0.3); }
      if (ra > 0.02) { u = (1 - smooth01(ra, 0, 1)) * 34; sheet(function () { return 0; }, function (x) { return 24 - u - 15 * smooth01(x, 40, 100) + 1.5 * m_sin(x * 0.04 + 1); }, M.sh1, M.sh1, m_floor(S.cx * 0.5), 0.6); }
      if (sto > 0.02) { u = (1 - smooth01(sto, 0, 1)) * 60; q = S.cx * 0.3; sheet(function () { return 0; }, function (x) { return 43 - u - 27 * smooth01(x, 30, 96) - 3 * smooth01(x, 96, 128) + 1.5 * m_sin((x + q) * 0.07); }, M.sh1, M.fib, m_floor(q)); sheet(function () { return 0; }, function (x) { return 32 - u * 1.2 - 40 * smooth01(x, 8, 76); }, M.sh2, M.sh2, m_floor(q * 1.6) + 40); }
    }
    q = HR && pg !== 11 ? LIDY[pg + 12 * (HR - 1)] : 0; /* no lid under the far storm */ S.lid += clamp((q - S.lid) * 0.5, -5, 5) * dt; if (S.lid > 0.6 && !off) { u = S.lid; q = m_floor(S.cx * 0.3); sheet(function () { return 0; }, function (x) { return u + 1.5 * m_sin((x + q) * 0.045) + (pg === 9 ? 2.5 * m_sin(x * 0.03) : 0); }, M.ldc, M.ldf, q + 20, 0.7); }
    S.wcl = clamp(S.wcl + (pg === 5 && HR ? dt : -dt) / 9, 0, 1); if (S.wcl > 0 && !off) [[0, 13, 74, 4], [66, 22, 50, 3], [118, 8, 60, 3.5], [30, 31, 46, 2.2]].forEach(function (g, n) { var L = g[2], x0 = (g[0] + S.cx * (1.3 + 0.2 * n)) % 196 - 66 - (1 - smooth01(S.wcl, 0, 1)) * 200, i, j, u, y, h; for (i = 0; i < L; i++) { u = i / L; x = m_round(x0 + i); if (x < 0 || x > 127) continue; h = g[3] * m_pow(m_sin(PI * m_pow(u, 0.6)), 0.7) * (0.75 + 0.25 * torn(i * 0.7 + n * 50)); y = g[1] - 3 * u + 0.8 * torn(i * 0.35 + n * 30); for (j = m_round(y - h); j < m_round(y + h * 0.5); j++) zs(x, j, j > y + h * 0.5 - 2.2 ? M.wc2 : M.wc1); } });
    if (!off) {
      if (Q[6] > 0.02) for (i = -1; i < 2; i++) { u = m_floor(S.pcx / 96) - i; x = S.pcx - m_floor(S.pcx / 96) * 96 + i * 96; q = ((u % 3) + 3) % 3; c = (1 - smooth01(Q[6], 0, 0.9)) * 40; j = [22, 17, 25][q] - c; var L6 = [54, 44, 50][q]; for (var n6 = 0; n6 < L6; n6++) { t = n6 / L6; y = [7.5 * m_pow(m_sin(m_pow(t, 0.7) * PI), 0.6), 5 * m_pow(m_sin(m_pow(t, 1.5) * PI), 0.6), 3 * m_pow(m_sin(t * PI), 0.5) + 5 * gs(t, 0.68, 0.17)][q] + torn(n6 * 0.5 + q * 40) * 0.5; for (i2 = m_round(j - y); i2 < j; i2++) zs(x + n6, i2, i2 > j - 2 - m_round(t * 1.4) ? M.pc2 : M.pc1); } }
      if (Q[8] > 0.02) { u = (1 - smooth01(Q[8], 0, 1)) * 40; sheet(function () { return 0; }, function (x) { return 20 - u + 4 * m_sin(x * 0.02 + 1); }, M.sh1, M.sh1, 30, 0.8); }
      if (Q[9] > 0.02) { u = (1 - smooth01(Q[9], 0, 1)) * 50; sheet(function () { return 0; }, function (x) { return 6 - u + 26 * smooth01(x, 50, 128); }, M.sh1, M.fib, m_floor(S.cx * 0.3), 0.7); }
      if (Q[10] > 0.02) { u = (1 - smooth01(Q[10], 0, 1)) * 40; sheet(function () { return 0; }, function (x) { return 22 - u - 8 * smooth01(x, 20, 110) + 2 * m_sin(x * 0.05); }, M.sh1, M.sh1, m_floor(S.cx * 0.3), 0.6); }
          }
    /* neighbours' lamps, one by one; a storm takes them out one by one */
    S.lt += clamp((pg === 4 ? -1 : k.lights || LITP[pg] ? 12 : 0) - S.lt, -1.6 * dt, 0.45 * dt); for (i = 0; i < RCW.length; i++) { q = RCW[i]; zr(q[0], q[1], 3, 4, S.lt > i ? M.win : M.wof); }
    var wn = m_min(1.7, k.wf + 0.55 * cdy + 0.9 * sto + 0.8 * wdy), sz = clr + 0.55 * cdy + 1.15 * sno + Q[6] + 0.9 * Q[10] + 0.8 * Q[11]; S.sm += dt * (3 + 2 * wn);
    if (!S.pu) S.pu = [[], []]; [[9, 19, 1], [119, 19, -1]].forEach(function (c, n) { var pl = []; for (var i = 0; i < 13; i++) { var u = ((S.sm + n * 3) / 3 + i * 0.62) % 8, f = S.pu[n][i]; if (!f || u < f[0]) f = S.pu[n][i] = [u, pg === 4 || sz < 0.45 ? 0 : sz, wn, wdy]; f[0] = u; if (f[1] < 0.12) continue; var wi = f[2], y = c[1] - u * 3.3 * (1 - m_min(0.88, wi * 0.55)), x = c[0] + 1 + m_sin(u * 0.9 - T * 0.5 + n) * (0.6 + u * 0.45) * (1 - 0.8 * f[3]) + c[2] * u * 0.8 * (1 - m_min(1, wi)) + wi * u * u * 0.9, r = (1 + u * 0.55) * f[1]; if (r > 0.4 && u < 8 - 4.4 * smooth01(cdy, 0.1, 0.8)) { ze(x, y, r, r * 0.78, M.smk); pl.push([u, x, y, r]); } } pl.sort(function (a, b) { return a[0] - b[0]; }); for (i = 1; i < pl.length; i++) { var pa = pl[i - 1], pb = pl[i], ds = m_sqrt((pa[1] - pb[1]) * (pa[1] - pb[1]) + (pa[2] - pb[2]) * (pa[2] - pb[2])); if (pb[0] - pa[0] > 0.9 || ds < 0.8 * (pa[3] + pb[3]) || dk < 0.05) continue; for (var e = 1; e < 6; e++) { u = e / 6; r = (pa[3] + (pb[3] - pa[3]) * u) * m_min(1, dk * 2); if (r > 0.4) ze(pa[1] + (pb[1] - pa[1]) * u, pa[2] + (pb[2] - pa[2]) * u, r, r * 0.78, M.smk); } } });
    /* in a gale the smoke lies down in one long torn ribbon */
    if (!S.rib) S.rib = pg === 5 ? [0, 1] : [0, 0]; if (S.rib[0] > 0 || pg !== 5 && S.rib[1] > 0) { S.rib[0] += dt / 3; S.rib[1] = m_min(1, S.rib[1] + dt / 3); if (S.rib[0] >= 1) S.rib = [0, 0]; } else if (pg === 5 && wdy > 0.25) S.rib[1] = m_min(1, S.rib[1] + dt / 4);
    if (S.rib[1] > 0) [[9, 19, 84], [119, 19, 12]].forEach(function (c, n) { for (var L = c[2] * S.rib[1], i = m_floor(c[2] * S.rib[0]); i < L; i++) { var u = i / c[2], h = (1.6 + 4 * m_sin(m_min(1, u * 1.15) * PI) * (0.7 + 0.25 * torn(i * 0.8 - S.sm * 6))) * m_min(1, (L - i) / 14), y = c[1] - 2 - 5 * smooth01(u, 0, 0.25) + 2.2 * m_sin(i * 0.09 - T * 2.2) * u - 2 * u; if (h > 0.6) zr(c[0] + i, y - h / 2, 1, m_max(1, m_round(h)), M.smk); } });
    /* weathervane */
    q = 0.35 + (0.3 + 0.9 * cdy) * m_sin(T * (0.35 + 0.25 * cdy)) + 0.5 * cdy * m_sin(T * 1.1) - S.va; q -= TAU * m_round(q / TAU); q = pg === 4 && sto > 0.3 ? 5 : pg === 5 && wdy > 0.3 ? 1.5 + 6 * gust(103) : q * 2.5; S.vv += (q - S.vv) * m_min(1, dt * (pg === 5 ? 4 : 2)); S.va += S.vv * dt;
    u = m_cos(S.va); if (m_abs(u) < 0.16) u = u < 0 ? -0.16 : 0.16; zr(104, 26, 1, 16, M.vn); for (i = -8; i <= 8; i++) { x = m_round(104 + i * u); zr(x, 29, 1, 1, M.vn); if (i > 4) zr(x, 29 - (8 - i), 1, 17 - 2 * i, M.vn); if (i < -5) zr(x, 28, 1, 3, M.vn); }
    ['.....r.', 'r...rrr', 'rr.rrrr', 'rrrrrr.', '.rrrrr.', '..rrr..'].forEach(function (r, j) { for (var i = 0; i < 7; i++) if (r.charAt(i) === 'r') zr(m_round(104 + (i - 3) * u), 21 + j, 1, 1, M.vn); });

    /* the snow has to be known before the cats stand on it */
    S.pile = clamp(S.pile + dt * (k.snow && P[3] > 0.12 ? 0.07 : k.snow ? 0 : -0.09), 0, 1); SY = -m_round(S.pile * 3);
    /* one shot: each cat notices the weather in its own time, ends its jump, gets up and goes: along the ridge, in or out of the attic window, up or down the chimney */
    if (sh !== S.pg) { if (pg === 1 && S.wp !== 1) S.pt = 0; S.pg = sh; S.wp = pg; }
    /* who stands left stays left. Where they must change sides Biscuit ducks in the middle and Ink jumps over him; at the window the one with the longer way goes first; behind each other they keep their distance */
    var tgA = STAGE[sh][0], tgB = STAGE[sh][1], gap = tgA === tgB ? 28 : m_min(28, m_abs(tgA - tgB) - 0.5), swp = false; [A, C2].forEach(function (a) { a.w = false; });
    if (S.hop) { swp = true; tgB = S.hop.w; tgA = S.hop.b; if (!C2.go) { C2.go = true; C2.v = C2.n = C2.m = 0; } S.hop.t += dt; u = clamp((S.hop.t - 0.25) / 1.25, 0, 1); A.go = true; A.m = A.n = A.v = A.h = 0; A.q = S.hop.a + (S.hop.b - S.hop.a) * u; A.f = S.hop.b < S.hop.a; if (S.hop.t > 1.7) { S.hop = null; A.n = 0; } }
    else if ((A.go || C2.go || A.pg !== sh || C2.pg !== sh) && tgA !== tgB && (A.q < C2.q) !== (tgA < tgB) && A.q !== C2.q && !(A.q <= 34 && C2.q <= 34)) { swp = true; u = A.q < C2.q ? -1 : 1; tgA = u < 0 ? 50 : 102; tgB = q = u < 0 ? 78 : 74;
      [A, C2].forEach(function (a) { if (!a.go && a.pg === sh && A.h > -0.6 && C2.h > -0.6) { a.go = true; a.m = a.q > 34 ? 0.2 : 0; a.v = a.n = 0; } });
      if (A.go && C2.go && A.m <= 0 && C2.m <= 0 && m_abs(A.q - tgA) < 0.3 && m_abs(C2.q - tgB) < 0.3 && A.h > -0.6 && C2.h > -0.6) S.hop = { a: A.q, b: 152 - tgA, w: q, t: 0 }; }
    [A, C2].forEach(function (a, n) {
      if (S.hop && !n) { a.t += dt; a.d = 0; if (a.pg !== sh) a.pg = sh; return; }
      var g = n ? tgB : tgA, d, p = a.pg, o = n ? A : C2, home; a.t += dt;
      if (p !== sh && !a.go && (acts(p, n) === acts(sh, n) && STAGE[p][n] === g || g === 30 && a.q <= 34 || n && acts(p, 1) === 9 && acts(sh, 1) === 27)) { a.pg = p = sh; a.d = 0; }
      if (p !== sh) {
        if (a.go) a.pg = sh;
        else { a.d += dt; if (o.h > -0.6 && a.d > (n && !(a.q <= 34 && g > 34) ? 1 : 0.45) && a.h > -0.6 && !(n && acts(p, 1) === 5 && S.ky < 42)) { a.pg = sh; if (g > 34 || a.q > 34) { a.go = true; a.m = a.q > 34 ? 0.28 : 0; a.v = 0; a.n = m_abs(g - a.q) < 3 ? 1 : 0; } } }
        if (a.go && sh === 0 && o.pg === 0 && S.cy > 0 && !o.go && o.h > -0.6) { o.go = true; o.m = 0.2; o.v = 0; o.n = 0; }
      } else a.d = 0;
      home = a.q <= 34; d = g - a.q;
      if (!a.go) { a.r = home ? m_min(1, a.r + dt * (n ? 1.3 : 2)) : 0; return; }
      if (a.m > 0) { a.m -= dt; a.f = d < 0; return; }
      if (home && g > 34 && !swp && (n ? tgA > tgB : tgB > tgA) && o.q < g && o.q < 34 + 24 && (n ? tgA : tgB) > 34) return; /* after you */
      if (home && g > 34 && (a.r > 0 || S.sb > 47)) { a.r = m_max(0, a.r - dt * 2.6); return; } /* down from the sill, wait for the sash */
      if (swp && m_abs(d) < 0.05) { a.v = 0; a.w = true; if (n || m_abs(o.q - a.q) > 27) a.f = o.q < a.q; return; }
      if (m_abs(d) < 0.05) { a.v = 0; if (home) a.go = false; else { a.n += dt; if (a.n > 0.28) { a.go = false; a.n = 0; } }
        if (!a.go) { a.t = 0; a.h = 0; if (sh === 0) S.cy = 0; if (n) { S.bs = 0; } else { S.st3 = 0; S.wt = 0; S.ct = 0.175; S.pl = false; } } return; }
      if (a.f !== d < 0 && !swp && o.q > 38 && (o.q - a.q) * d > 0 && m_abs(o.q - a.q) < 33 && o.go) { a.v = 0; a.w = true; return; } /* he does not turn round into the other's face */
      if (a.n > 0 && a.n < 1 || a.f !== d < 0) { a.n = 0; a.v = m_min(a.v, 6); } a.v = m_min(a.v + dt * 70, n ? 22 : 30, 5 + m_abs(d) * 5); a.f = d < 0; u = a.q + clamp(d, -a.v * dt, a.v * dt); if (!(a.q <= 38 && u <= 38) && o.q > 38 && m_abs(u - o.q) < (swp ? 27.5 : gap) && m_abs(u - o.q) < m_abs(a.q - o.q)) { a.v = 0; a.w = true; } else a.q = u; a.h -= clamp(a.h, -14 * dt, 14 * dt);
    });
    function travel(a, b) { var q = a.q, x = q - 4, y = 0, d = false, u, k = 1; if (q <= 34) return; if (q < 50) { k = u = (q - 34) / 16; x = b ? 27 + 19 * u : 18 + 28 * u; y = 5 - (b ? 13 : 30) * u * (1 - u) + 20 * (1 - smooth01(q, 34, 40)); if (u < 0.6) d = true; } else if (q <= 102) y = m_round(ridgeY(m_max(50, x + 6)) - 51); else { u = (q - 102) / 14; k = 1 - u; x = 98 + 12 * u; y = -31 * u - (b ? 14 : 34) * u * (1 - u); } y = m_round(y + a.h + SY * k); var h = d ? B.slice(pI(0, 0), pI(0, 64)) : null; if (!b && S.hop) { u = clamp((S.hop.t - 0.25) / 1.25, 0, 1); if (u > 0 && u < 1) leapA(x, 38 + SY - 27 * m_pow(4 * u * (1 - u), 0.6), a.f); else crouchA(x, 43 + SY, a.f); } else if (a.m > 0 || a.n > 0 || a.w) { if (b) crouchB(x, 43 + y, !a.f, 'open', -0.5, 0.1); else crouchA(x, 43 + y, a.f); } else if (b) walkB(x, 50 + y, a.f); else walkA(x, 50 + y, a.f); if (h) for (var j = 0; j < 64; j++) for (var i = 0; i < (q < 42 && j > 52 ? 64 : 46); i++) if (i < 11 || i > 45 || D3(h[pI(i, j) - pI(0, 0)])) B[pI(i, j)] = h[pI(i, j) - pI(0, 0)]; }
    function D3(m) { return DD[m] > 3.85 || DD[m] < 3.6; } /* half way through the window: walls and frame stay in front */
    var inA = !A.go && A.q <= 34, inB = C2.q <= 34 && (!C2.go || C2.r > 0), home = inA && A.r > 0.5 || inB && C2.r > 0.5; inA = A.q <= 34 && (!A.go || A.r > 0); function way(a, n) { return a.go && (a.q <= 34 ? STAGE[sh][n] > 34 : a.q < 62 || STAGE[sh][n] <= 34); } 
    /* attic window: sash up when dry, down when wet; lamp or candle once somebody is in */
    S.sb += clamp((SHUT[sh] && !way(A, 0) && !way(C2, 1) ? 56 : 46) - S.sb, -24 * dt, 14 * dt); q = 1 - m_exp(-dt * 0.7); S.lm += ((sh === 2 ? (home ? 1 : 0) : LAMP[sh] * (HR ? smooth01(dk, 0.5, 0.9) : 1)) - S.lm) * q; S.cd += ((pg === 4 && home ? 1 : 0) - S.cd) * q;
    /* evenings: somebody is at home, a shadow on the lamplight; comes in and goes out sideways, behind the window frame */
    q = HR ? LATE[pg + 12 * HR - 12][6] : ''; if (sh === 24) { u = S.sg % 27; q = u > 9 && u < 20 ? 'look' : ''; } if (A.q < 46 || C2.q < 46 || S.lm < 0.3) q = ''; if (q && S.pp <= 0) S.pw = q; S.pp = clamp(S.pp + (q && q === S.pw ? dt : -dt) / 1.6, 0, 1);
    if (S.pp > 0) (function () { var o = m_round((1 - smooth01(S.pp, 0, 1)) * 34), w = S.pw, b = o ? m_round(m_abs(m_sin(S.pp * 9))) : 0, a, i, u; function el(x, y, rx, ry, m) { x += o; y += b; for (var j = -ry; j <= ry; j++) for (var i = -rx; i <= rx; i++) if (i * i / (rx * rx + 0.6) + j * j / (ry * ry + 0.6) <= 1) dot(x + i, y + j, m); } function bx(x, y, w, h, m) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) dot(x + i + o, y + j + b, m); } function dot(x, y, m) { x = m_round(x); y = m_round(y); if (y < 56 && x > 8 && x < 47 && (B[pI(x, y)] === M.rin || B[pI(x, y)] === M.sil || B[pI(x, y)] === M.si2)) B[pI(x, y)] = m || M.sil; }
      if (w === 'look') { el(27, 41, 5, 6); el(27, 33, 2, 2); bx(24, 45, 7, 4); el(27, 55, 11, 7); bx(15, 53, 4, 3); bx(35, 53, 4, 3); }
      else if (w === 'read') { el(17, 52, 5, 9, M.si2); el(23, 40, 4, 5); bx(28, 40, 1, 2); el(18, 38, 2, 2); bx(21, 44, 4, 4); el(22, 53, 7, 8); u = T % 7 < 0.5 ? 1 : 0; for (i = 0; i < 6; i++) bx(30 + i, 47 - i - u, 2, 4, M.si2); bx(27, 50, 5, 2); }
      else if (w === 'eat') { a = smooth01(m_sin(T * 1.3), -0.3, 0.7); el(20, 40, 4, 5); bx(25, 40, 1, 2); el(15, 38, 2, 2); bx(18, 44, 4, 4); el(18, 54, 7, 9); bx(26, 52, 17, 4, M.si2); bx(31, 49, 8, 3); for (i = 0; i < 9; i++) { u = i / 8; bx(23 + 9 * u - 5 * a * u, 50 - 1 * u - 6 * a * u, 2, 2); } }
      else { a = m_sin(T * 1.6); el(22, 40, 4, 5); bx(27, 40, 1, 2); el(18, 34, 2, 2); bx(20, 44, 4, 4); el(21, 55, 8, 9); bx(30, 49, 12, 7, M.si2); bx(29, 48, 14, 1); for (i = 0; i < 8; i++) { u = i / 7; bx(25 + (9 + 2 * a) * u, 50 - 5 * m_sin(u * PI * 0.8), 2, 2); } bx(34 + 2 * a, 43, 1, 6); for (i = 0; i < 6; i++) { u = (T * 0.35 + i / 6) % 1; dot(36 + o + 2 * m_sin(u * 6 + i), 47 - u * 13, M.stm); } }
    })();
    for (j = 33; j < 56; j++) { i = j < 45 ? 7 - m_round((j - 33) * 0.35) : 3 + (j > 50 ? 1 : 0); q = wdy > 0.05 ? wdy * gust(27) * 4 * m_sin((j - 33) / 23 * 2.6) + wdy * m_sin(T * 4 - j * 0.3) * (j - 33) / 16 : 0; i = m_round(i + (2 - i) * m_min(1, ra + sto + Q[8])); zr(10, j, m_max(2, i + q), 1, M.cur); zr(45 - i + m_min(0, q * 0.4), j, i - m_min(0, q * 0.4), 1, M.cur); }
    zr(27, 30, 1, 4, M.frm); zr(12, 34, 31, 1, M.frm); zr(11, m_round(S.sb), 33, 1, M.frm); zr(7, 56, 41, 1, M.frm);
    u = 1 - m_max(S.lm, S.cd); if (u > 0.3) for (j = 37; j < S.sb - 1; j++) { zr(39 - (j - 39), j, 3, 1, M.gls); zr(22 - (j - 39) * 0.9, j, 2, 1, M.gls); }
    zr(9, 58, 37, 3, M.bx); for (i = 0; i < 9; i++) { x = 10 + i * 4; zr(x, 56 + i % 2, 3, 2, i % 3 === 1 ? M.fl2 : M.fl1); zr(x + 3, 57, 1, 1, M.lf); }
    var st = pg === 4, cy, d, g, cl;
    if (inA) { /* Ink: upright, slim, thin tail laid along the sill */
      S.sA = clamp(S.sA + (HR && LATE[sh < 12 ? 0 : sh - 12][7] & 1 ? dt : -dt) / 2, 0, 1); cy = 36 + m_round((1 - A.r) * 20 + 4 * smooth01(S.sA, 0, 1) + (S.sA > 0.9 && m_sin(T * 0.9) > 0 ? 1 : 0)); g = m_sin(T * 0.37) + 0.5 * m_sin(T * 0.83); d = S.sA > 0.3 ? 0 : g > 0.75 ? 1 : g < -0.85 ? -1 : 0; inkFace(11, cy, d, S.sA > 0.5 || T % 6.1 < 0.3 ? 'shut' : 'open', FJ, 56);
      if (A.r > 0.95) { zr(12, 55, st ? 11 : 13, 1, M.cin); u = m_sin(T * 0.7); if (st) zr(23, 53 + (u > 0.3 ? 1 : 0), 1, 3, M.cin); else { zr(24, 54, 2, 1, M.cin); zr(25, 52 + (u > 0.2 ? 1 : 0), 1, 3, M.cin); } } }
    if (inB) { /* Biscuit: round, tail wrapped along the sill under his paws */
      S.sB = clamp(S.sB + (HR && LATE[sh < 12 ? 0 : sh - 12][7] & 2 ? dt : -dt) / 2, 0, 1); cy = 43 + m_round((1 - C2.r) * 20 + 2 * smooth01(S.sB, 0, 1) + (S.sB > 0.9 && m_sin(T * 0.9 + 2) > 0 ? 1 : 0)); g = m_sin(T * 0.29 + 2.4); d = g > 0.7 ? 1 : g < -0.6 ? -1 : 0; u = (T + 4) % 15; if (S.sB > 0.3) { u = 9; d = 0; } faceB(28, cy, FI, u < 2.2 ? 0 : d, u < 2.2 ? 'yawn' : S.sB > 0.5 || (T + 1.7) % 4.7 < 0.3 ? 'shut' : 'open', 56);
      if (C2.r > 0.95) for (i = 0; i < 13; i++) { q = i > 10 ? M.iw : i % 4 > 1 ? M.is : M.io; zs(44 - i, 55, q); if (i < 3 || i > 10) zs(44 - i, 54 - (i > 10 && m_sin(T * 0.53) > 0.5 ? 1 : 0), q); } }
    S.bwi = clamp(S.bwi + ((sh === 14 || sh === 34) && home ? dt : -dt) / 1.5, 0, 1); if (S.bwi > 0) { y = 52 + m_round(6 * (1 - smooth01(S.bwi, 0, 1))); if (y < 56) { zr(22, y, 8, 1, M.bwl); zr(23, y + 1, 6, m_min(3, 55 - y), M.bwl); for (i = 0; i < 3 && S.bwi === 1; i++) { u = (T * 0.4 + i / 3) % 1; zs(25 + i + m_round(m_sin(u * 5 + i)), m_round(51 - u * 8), M.stm); } } }
    if (S.cd > 0.05) { var cy0 = m_round(12 * (1 - smooth01(S.cd, 0.05, 0.6))); zr(25, 48 + cy0, 2, 8 - cy0, M.cnd); if (S.cd > 0.6) { q = m_sin(T * 2.1) + 0.6 * m_sin(T * 3.7) > 0.5 ? 1 : 0; zr(25, 45, 2, 3, M.flm); zr(25 + q, 43, 1, 2, M.flm); } }

    /* pigeons fly in, perch, and fly out. Breezy: hunted. Rain: fluffed up in a row on the ridge */
    if (on(A, 1)) S.pt += dt; var roost = HR > 0 && pg === 1; if (S.pt > 27) S.pt -= 27; t = S.pt;
    S.pg4.forEach(function (p, i) {
      var hx = [80, 93, 107, 67][i], want = pg === 1 && i < 3 && (cdy > 0.4 || p.s === 2) && (roost || t < 15.5 + i * 0.12 || t > 22 + i * 1.3) || pg === 2 && HR < 2 && (ra > 0.5 + i * 0.1 || p.s === 2), fx = hx, fy = m_round(ridgeY(hx + 6)) - 9, st = 0, u; p.t += dt;
      if (p.s === 0 && want) { p.s = 1; p.t = 0; } if (p.s === 1 && p.t > 2) p.s = 2; if (p.s === 2 && !want) { p.s = 3; p.t = 0; } if (p.s === 3 && p.t > 3) { p.s = 0; } if (!p.s) return;
      var b = [M.pg1, M.pg2, M.pg1, M.pg3][i], w = [M.pg2, M.pg1, M.pg1, M.pg1][i], nk = [M.pgn, M.pgn, M.pg2, M.pg4][i], sm = i === 2;
      /* in from beyond the edge, braking on spread wings; out with a crouch, then beating wings right past the edge */
      if (p.s === 1) { u = p.t / 2; fx += (1 - u) * (1 - u) * (132 - hx); fy -= (1 - u) * 36; st = 1; } if (p.s === 3 && p.t > 0.3) { u = (p.t - 0.3) / 2.7; fx += (0.3 * u + 0.7 * u * u) * (133 - hx); fy -= 46 * u * (1.4 - u * 0.5) + i * 2 * u; st = 1; }
      var pm = { n: nk, o: M.pgf, b: b, w: st || p.s === 3 ? (sm ? M.pg2 : nk) : w, f: M.pgf };
      if (st) { q = flap(p.t + i * 0.13); if (p.s === 1 && p.t > 1.6) sp(sm ? SFB : PFB, pm, fx - (sm ? 0 : 2), fy + (sm ? 3 : -1)); else sp(sm ? SF[q] : PF[q], pm, fx, fy + (sm ? 1 : 0), p.s === 3); }
      else if (p.s === 3) sp(sm ? PIG3.slice(0, 8) : PFC, pm, fx, fy + (sm ? 1 : 0), true);
      else if (ra > 0.4 || roost && p.t > 3) { q = (T * 0.5 + i * 1.3) % 4; sp(sm ? ['.........', '.........', '..nnn....', '.onnnn...', '.bbbbbb..', '.bbwwwbb.', '.bbbwwbb.', '..bbbbb..', '...f.f...'] : i === 1 ? ['.............', '.............', '...bbbbb.....', '.nbbbbbbbbb..', 'nnnbbwwnwwnb.', 'nnbbbwwnwwnbb', '.bbbbbbbbbbb.', '..bbbbbbbbb..', '....f..f.....'] : ['....nnn....', '...nnnnn...', '..onnnnnb..', '..bbbbbbbb.', '.bbbwwwwwb.', '.bbbbwwwwbb', '.bbbbbbbbb.', '..bbbbbbb..', '....f.f....'], { n: nk, o: M.pgf, b: b, w: w, f: M.pgf }, fx + (q < 0.7 && !roost ? m_round(m_sin(T * 9)) : 0), fy, i % 2 === 1); }
      else { q = (T * 0.8 + i * 1.37) % 3; sp(sm ? PIG3 : i === 1 ? PIG2 : q < 0.5 ? PECK : PIG, { n: nk, o: M.pgf, b: b, w: w, f: M.pgf }, fx, fy + (sm && q < 0.4 ? 1 : 0), i % 3 === 1); }
    });

    /* Ink sitting with his back to us: look 0 away, -1 or 2 over a shoulder; sideA side-on */
    function sitA(x, y, look) { R(A, x, y + 50); tail(x + 6, 50 + y, 1.25, 0.13, 1, 22, 0, M.cat); sp(AB, M.cat, x, 37 + y); if (look) head('A', 'q', blA, x + (look > 0 ? 1 : -1), 24 + y, look > 0); else head('A', 'f', 'back', x, 24 + y); }
    function sideA(x, y, flip) { R(A, x, y + 50); tail(flip ? x + 1 : x + 11, 49 + y, flip ? PI - 0.3 : 0.3, 0.13, flip ? 1 : -1, 19, 0, M.cat); sp(AS, M.cat, x, 37 + y, flip); head('A', 's', blA, flip ? x + 3 : x - 3, 24 + y, flip); }
    if (A.go) travel(A, false); if (C2.go) travel(C2, true); oy = SY; function on(a, p) { return !a.go && acts(a.pg, a === A ? 0 : 1) === p; }
    if (on(A, 0) || on(C2, 0)) { /* A keeps watch, stretches and leaps over B; B dozes, yawns, waddles to the other end */
      var bow = S.rbt >= 0; if (bow) { S.cy = 0; S.bw = (S.bw || 0) + dt; } else S.bw = 0; if ((pg !== 0 || on(A, 0) && on(C2, 0)) && !bow) S.cy += dt; c = S.cy % 34; var sw = m_floor(S.cy / 34) % 2, a1 = sw ? 84 : 58, b1 = sw ? 56 : 80, sy = 0, ax = a1, bx1 = b1, ay = 0;
      if (c >= 13 && c < 24) { u = clamp((c - 14.9) / 1.35, 0, 1); ax = a1 + (b1 + (sw ? 2 : 4) - a1) * u; if (u > 0 && u < 1) ax -= sw ? 6 * u * u : 8 * (1 - u) * (1 - u); bx1 = b1 + (a1 - (sw ? 4 : 2) - b1) * clamp((c - 14.75) / 2.6, 0, 1); if (c < 15.6) ax += (sw ? 9 : -9) * smooth01(c, 14.3, 14.6) * (1 - smooth01(u, 0, 0.4)); ay = -27 * m_pow(4 * u * (1 - u), 0.6); } else if (c >= 24) { ax = b1 + (sw ? 2 : 4); bx1 = a1 - (sw ? 4 : 2); }
      if (on(C2, 0)) { C2.q = bx1 + 4; y = 50 + sy; if (bow) { if (S.bw < 16) sitB(bx1, y, S.bw > 8 && S.bw < 10, T % 4.1 < 0.25); else backB(bx1, y, m_sin(T * 0.23) > 0.5 ? 2 : 0); } else if (c >= 14.75 && c < 17.35) walkB(bx1, y, !sw); else if (c > 4 && c < 10 || c >= 10 && c < 13 && k.w3[2] > 0.5) sitB(bx1, y, c > 6 && c < 8, T % 4.1 < 0.25); else loafB(bx1, y, c >= 17.35 ? !sw : !!sw); }
      if (on(A, 0)) { A.q = ax + 4; if (ay < -4) { leapA(ax, 38 + sy + ay, sw === 1); } else if (c > 14.5 && c < 16.5) crouchA(ax, 43 + sy, sw === 1); else if (bow) sitA(ax, sy, m_sin(T * 0.4) > 0.6 ? 1 : 0); else if (c > 24.5 && c < 27.5) { sp(CATR, M.cat, ax - 2, 39 + sy, !sw); head('A', 'q', 'shut', sw ? ax + 5 : ax - 4, 36 + sy, !!sw); } else if (c > 9.5 && c < 14) sideA(ax, sy, !sw); else sitA(ax, sy, c % 9 > 6 ? 2 : c % 9 > 3 ? -1 : 0); }
    }
    { /* stalk, pounce, miss */
      if (on(A, 1)) {
        if (t < 15.4) { x = 50 + (t < 5 ? 0 : 2 * smooth01(t, 5, 14) + m_sin(m_min(t, 14) * 2.2) * 0.8); q = t > 13.6 ? m_round(m_sin(t * 9)) * 0.6 : 0; creepA(x + q, 43); for (i = 0; i < 11; i++) { u = i / 10; zo(x + 1 - i * 0.75, 46 - i * 0.55 + m_sin(T * 3 + u * 2) * u * 1.6, 2, 2, M.cat); } }
        else if (t < 16.6) { u = (t - 15.4) / 1.2; x = 52 + 20 * u; creepA(x, 43 - m_round(26 * u * (1 - u))); }
        else if (t < 22) { x = 72; sitA(x, 0, t > 18.6 ? 2 : -1); } else { x = 70 - 20 * (t - 22) / 5; walkA(x, 50, true); }
        A.q = x + 4;
      }
      if (on(C2, 1)) { restB(111, 20, (T + 3) % 17 < 1.8 ? 'yawn' : 'shut'); }
    }

    /* ---- dusk and night ---- */
    if (on(A, 20)) sitA(A.q - 4, 0, T % 11 > 8.5 ? (pg === 0 || pg === 7 ? 2 : -1) : 0);
    if (on(C2, 20)) backB(C2.q - 4, 50, pg === 5 ? m_round(gust(94) * 2) : T % 9 > 6 ? -1 : 0);
    if (on(C2, 31)) sitB(C2.q - 4, 50, T % 13 > 11, T % 4.1 < 0.25, T % 7 > 4.5 ? -1 : 0);
    if (sh !== 24) S.sg = 0;
    if (on(A, 21) || on(C2, 21)) { /* a duet on the ridge; the neighbour comes to look; then they go on */
      if (on(A, 21) && on(C2, 21)) S.sg = (S.sg || 0) + dt; t = S.sg % 27; q = t > 1 && t < 9.5 || t > 16 && t < 26; u = t % 3.2;
      if (on(A, 21)) { i = q && u < 1.9 ? 1 : 0; x = A.q - 4; R(A, x, 50); tail(x + 1, 49, PI - 0.3, 0.13, 1, 19, 0, M.cat); sp(AS, M.cat, x, 37, true); head('A', 'q', i ? 'sing' : t > 10 && t < 15 ? 'stare' : blA, x + 3 - (t > 10 && t < 15 ? 3 : 0), 24 - i, !(t > 10 && t < 15)); }
      if (on(C2, 21)) { i = q && u > 1.2 && u < 3 ? 1 : 0; x = C2.q - 4; R(C2, x, 50); bush(x + 14, 49, 0.1, 0.42, 7, 0.05); faceB(x, 36 - i, FB, t > 10 && t < 15 ? -1 : 0, i ? 'happy' : T % 4.1 < 0.25 ? 'shut' : 'open', 64); }
      if (q && (S.ntt = (S.ntt || 0) + dt) > 0.8) { S.ntt = 0; S.nts.push({ x: u < 1.6 ? 76 : 98, y: u < 1.6 ? 29 : 32, t: 0, k: S.nts.length % 2 }); }
    }
    S.nts = S.nts.filter(function (n) { n.t += dt; n.y -= 6 * dt; x = n.x + 2.5 * m_sin(n.t * 2) + n.t * 2; if (n.y < 11) return false; sp(n.k ? ['.nn', '.n.', '.n.', 'nn.', 'nn.'] : ['.nnnn', '.n..n', '.n..n', 'nn.nn', 'nn.nn'], { n: M.nte }, x, n.y - oy); return true; });
    if (on(C2, 22)) { /* supper on the roof: Biscuit first, of course */
      x = C2.q - 4; q = m_sin(T * 5) > 0 ? 1 : 0; i = T % 9 < 6.5; bush(x + 17, 48, 0.4, -0.16, 7, 0.1); sp(BH, FB, x, 43); R(C2, x, 50); head('B', 'q', i ? 'shut' : 'open', x - 3, i ? 36 + q : 34, false); }
    q = sh === 18 && on(C2, 22) ? 1 : 0; S.dsh = clamp((S.dsh || 0) + (q ? dt : -dt) * 1.2, 0, 1); if (S.dsh > 0 && (sh === 18 || S.dsh > 0)) { u = smooth01(S.dsh, 0, 1); x = m_round(50 + 5 * u); zr(x, 48 + oy, 8, 1, M.bw5); zr(x + 1, 49 + oy, 6, 2, M.bw5); zr(x + 2, 47 + oy, 4, 1, M.fsh); }
    if (on(A, 22)) { /* she washes, and pretends not to look */
      x = A.q - 4; t = T % 8; R(A, x, 50); tail(x + 11, 49, 0.3, 0.13, -1, 19, 0, M.cat); sp(AS, M.cat, x, 37); if (t < 5) { u = m_sin(T * 6) > 0 ? 1 : 0; head('A', 'q', 'shut', x - 3, 25, false); for (i = 0; i < 6; i++) zo(x + 2 - i, 45 - m_round(i * 0.6), 3, 2, M.cat); for (i = 0; i < 6; i++) zo(x - 5 + (i > 3 ? 1 : 0), 42 - i - u, 3, 2, M.cat); zo(x - 4, 36 - u, 3, 2, M.cat); } else head('A', 'q', blA, x - 3, 24, false); }
    if (on(A, 23)) { /* night walk: out along the ridge, a long look, and home */
      S.nw2 = (A.t < 0.1 ? 0 : S.nw2 || 0) + dt; q = pg === 1 ? 3 : 18; t = S.nw2 % (13 + q / 3); u = q / 6; var ny = pg === 3 ? 7 : 0, nx = 50;
      if (t < 4) sitA(50, 0, t < 2 ? 2 : -1); else if (t < 4 + u) { nx = 50 + q * (t - 4) / u; walkA(nx, 50 + ny * smooth01(nx, 50, 54), false, ny > 0); } else if (t < 9 + u) { nx = 50 + q; creepA(nx, 43 + ny * smooth01(nx, 50, 54)); for (i = 0; i < 11; i++) zo(nx + 1 - i * 0.7, 46 + ny - i * 0.6 + m_sin(T * 2 + i * 0.2) * i * 0.13, 2, 2, M.cat); } else if (t < 9 + 2 * u) { nx = 50 + q - q * (t - 9 - u) / u; walkA(nx, 50 + ny * smooth01(nx, 50, 54), true, ny > 0); } else sitA(50, 0, 0);
      A.q = nx + 4; if (pg === 3 && S.pile > 0.8 && m_abs(nx - (S.lp || 0)) > 4.5) { S.lp = nx; S.pq = !S.pq; S.pr.push([m_round(nx + 7), m_round(52 + SY + ny * smooth01(nx, 50, 54)) + 3 + (S.pq ? 2 : 0), 0]); } }
    if (on(A, 26)) { x = A.q - 4; q = m_sin(T * 9) > 0.6 ? 1 : 0; tail(x + 2, 48, PI + 0.6, 0.12, 1, 9, 0, M.cat, 0.3); sp(CATK, M.cat, x, 45); R(A, x, 50); head('A', 'q', T % 3.3 < 0.3 ? 'shut' : 'wide', x + 9 - q, 37, true); } /* ducks down beside the cat with the pot */
    if (on(A, 28)) { x = A.q - 4; q = m_sin(T * 0.9) > 0 ? 1 : 0; tail(x + 1, 49, PI + 0.2, 0.14, 1, 12, 0, M.cat, 0.3); sp(CATK, M.cat, x - 4, 44); R(A, x, 50); head('A', 'q', T % 12 > 9.5 ? 'open' : 'shut', x + 8, 36 + q, true); } /* nose to nose, out of the wind */
    if (on(C2, 28)) loafB(C2.q - 4, 50, false, T % 10 > 8.6 ? 'half' : 'shut');
    oy = 0;
    /* bats at dusk: they come from behind the attic and are gone past the edge */
    if ((sh === 12 || sh === 18) && S.bts.length < 3 && rU() < dt * 0.35) S.bts.push({ x: rR(44, 50), y: rR(24, 34), v: rR(13, 19), t: rR(0, 5) });
    S.bts = S.bts.filter(function (b) { b.t += dt; b.x += b.v * dt * (1 + 0.5 * m_sin(b.t * 2.3)); y = b.y + 5 * m_sin(b.t * 1.7) + 2 * m_sin(b.t * 4.1) - (b.x - 46) * 0.1; if (b.x > 134) return false; sp([['b.....b', 'bb.b.bb', '.bbbbb.', '...b...'], ['.......', '..bbb..', 'bbbbbbb', 'b..b..b'], ['...b...', '.bbbbb.', 'bb.b.bb', 'b.....b'], ['.......', '..bbb..', 'bbbbbbb', 'b..b..b']][m_floor(b.t * 9) & 3], { b: M.bat }, b.x, y); return true; });
    /* an owl on the right-hand chimney on dry nights; flies in, looks about, flies off */
    q = sh === 24 || sh === 30 || sh === 27; S.owl = clamp(S.owl + (q ? dt : -dt) / 3, 0, 1); if (S.owl > 0) { u = smooth01(S.owl, 0, 1); x = 116 + (1 - u) * 20; y = 12 - 6 * m_sin(u * PI); if (S.owl < 1) sp(m_sin(T * 14) > 0 ? ['w.........w', 'ww.bbbbb.ww', '.wwbwbwbww.', '..wbbbbbw..', '...bbbbb...', '....bbb....'] : ['...........', '...bbbbb...', '..wbwbwbw..', '.wwbbbbbww.', 'ww.bbbbb.ww', 'w...bbb...w'], { b: M.ow1, w: M.ow2 }, x - 1, y); else { i = T % 12 > 9 ? 1 : T % 12 > 6 ? -1 : 0; sp(['b.....b', 'bbbbbbb', 'bwwbwwb', 'bwwbwwb', 'bbbwbbb', 'bwbwbwb', 'bbwbwbb', '.bbbbb.'], { b: M.ow1, w: M.ow2 }, 117, 12); if (T % 5.3 > 0.25) { zs(118 + (i > 0 ? 1 : 0), 14, M.win); zs(121 + (i < 0 ? 0 : 1), 14, M.win); } } }
    /* snow: thick white paper on everything */
    if (S.pile > 0.05) {
      var PL = S.pile, n = m_round(PL * 3), D = DD; for (x = 0; x < W; x++) { var pd0 = 0; for (y = 8; y < 60; y++) { i = pI(x, y); var b = B[i], d = D[b]; if (d > pd0 + 0.05 && d >= 1 && d <= 3.56 && d !== 2.6 && b !== M.win && b !== M.wof && b !== M.vn && b !== M.smk) for (j = 0; j < n && y + j < 64; j++) { q = D[B[i + j * ST]]; if (q === d || q > 3.4 && q < 3.6 && d > 3.4) B[i + j * ST] = j === n - 1 && n > 2 ? M.sn2 : M.sn1; } if (d > pd0) pd0 = d; if (d >= 3.5) break; } }
      for (x = 0; x < W; x++) { var top = ridgeY(x) - PL * (x < 50 ? 1.6 : 3 + 1.2 * m_sin(x * 0.11 + 1) + (x > 98 && x < 112 ? -1.5 : 0)); for (y = m_round(top); y < H; y++) { u = y - top; if (u < PL * 40) zs(x, y, u > 7 + 2 * m_sin(x * 0.09) ? M.sn2 : M.sn1); } }
      S.pr = S.pr.filter(function (p) { p[2] += dt / 26; return p[2] < 1; }); S.pr.forEach(function (p) { i = B[pI(m_round(clamp(p[0], 0, 127)), m_min(63, m_round(p[1]) + 1))]; if (i === M.sn1 || i === M.sn2) zr(p[0], p[1], 2, p[2] < 0.7 ? 2 : 1, M.sn3); });
    }
    /* a cat rolls two snowballs into a snow-cat; when the snow ends they roll away down the roof */
    var s = S.sc, bx = 81, by = 44, hx2 = 81, hy = 33, r1 = 7.4, r2 = 5, face = s > 20.5, scf = s > 22;
    if ((pg === 3 || A.pg === 3) && !S.sr) { if (S.pile > 0.3 && on(A, 3)) S.sc = s = m_min(24, s + dt); } else if (s > 0) { S.sr += dt; if (S.sr > 2.6 || s < 2) { S.sr = 0; S.sc = s = 0; } }
    if (s > 2) {
      if (s < 9) { u = (s - 2) / 7; r1 = 2 + 5.4 * u; bx = 70 + 11 * u; by = 51 - r1; r2 = 0; } else if (s < 12) r2 = 0; else if (s < 17) { u = (s - 12) / 5; r2 = 2 + 3 * u; hx2 = 63 + 5 * u; hy = 50 - r2; } else if (s < 18) { u = s - 17; hx2 = 68 + 13 * u; hy = 45 - 12 * u - 30 * u * (1 - u); }
      if (S.sr) { u = S.sr; q = m_max(0, u - 0.5); if (r2) { hx2 += u * u * 16; hy = m_min(ridgeY(m_min(127, hx2)) - 7, hy + u * u * 26); if (hx2 > 134) r2 = 0; } bx += q * q * 14; by = m_min(66, bx < 105 ? by : ridgeY(m_min(127, bx)) - 8); }
      if (bx < 138) { ze(bx, by, r1 + 0.4, r1, M.snb); if (r1 > 6) { zr(bx + 4, by - 4, 3, 8, M.sns); } }
      if (r2) { x = m_round(hx2) - 7; y = m_round(hy) - 33; ze(x + 7, 33 + y, r2 + 1, r2, M.snb); if (s > 19) { zp([[x + 1, 25 + y], [x + 6, 29 + y], [x + 1, 33 + y]], M.snb); zp([[x + 14, 25 + y], [x + 14, 33 + y], [x + 9, 29 + y]], M.snb); zr(x + 10, 34 + y, 3, 3, M.sns); }
        if (face) { zr(x + 4, 32 + y, 2, 2, M.coal); zr(x + 9, 32 + y, 2, 2, M.coal); zr(x + 7, 34 + y, 1, 1, M.scf); } if (scf) { zr(x + 2, 38 + y, 11, 2, M.scf); for (i = 0; i < 7; i++) zr(x + 12 + i, 38 + y + m_round(m_sin(S.wv * 1.1 - i * 0.55) * i * 0.22), 1, 3, i % 4 < 2 ? M.scf : M.sc2); } }
    }
    oy = SY; {
      if (on(C2, 3)) { loafB(98, 50, false); }
      if (on(A, 3)) { var wx = 50, fl = false, wy = 0, mv = false; sy = 0;
        if (s < 2 || S.sr) { mv = false; } else if (s < 9) { wx = bx - r1 - 18; mv = true; } else if (s < 12) { wx = 55 - 12 * smooth01(s, 9, 11.6); fl = true; mv = s < 11.6; } else if (s < 17) { wx = hx2 - r2 - 18; mv = true; } else if (s >= 24) { S.st3 = (S.st3 + dt) % 40; q = S.st3; if (q < 10) wx = 50; else { mv = true; if (q < 25) wx = 50 + 20 * (q - 10) / 15; else { wx = 70 - 20 * (q - 25) / 15; fl = true; } wy = 7 * smooth01(wx, 50, 54); } }
        if (mv) { walkA(wx, 50 + sy + wy, fl); if (m_abs(wx - (S.lp === undefined ? -99 : S.lp)) > 4.5) { S.lp = wx; S.pq = !S.pq; if (S.pile > 0.8) S.pr.push([m_round(wx + 7), m_round(52 + SY + wy) + 3 + (S.pq ? 2 : 0), 0]); } }
        else sideA(wx + 2, sy, true);
        A.q = wx + 4 < 50 ? 50 : wx + 4; }
    }

    oy = 0;
    /* windy: gusts carry leaves and a newspaper, a red kite loops, one cat leaps, the other holds on */
    skp = true;
    if (pg === 5 && S.lv.length < 18 && rU() < dt * 5) S.lv.push({ x: rR(-20, -4), y: rR(16, 46), c: S.lv.length % 3, ph: rR(0, 6), t: 0 });
    S.lv = S.lv.filter(function (l) { var g = gust(l.x), gone = pg !== 5; l.x += (5 + l.ph * 0.9 + (26 + l.ph * 7) * g + (gone ? 40 : 0)) * dt; l.y += ((l.y < ridgeY(clamp(l.x, 0, 127)) - 3 ? 5 : 0) - 15 * g * (l.y > 14 ? 1 : 0)) * dt; l.t += dt * (0.6 + 5 * g); if (l.x > 132) { if (gone) return false; l.x = rR(-24, -4); l.y = rR(18, 46); }
      var m = [M.lf1, M.lf2, M.lf3][l.c], y = l.y + m_sin(l.t * 1.3 + l.ph) * 1.6; if (y < 18 && l.x < 62) return true; sp([['.ll.', 'llll', '.ll.'], ['..ll', '.lll', 'll..'], ['ll..', 'lll.', '..ll']][m_floor(l.t + l.ph) % 3], m, l.x, y); return true; });
    if (S.nx < 150) { S.nx += (12 + 34 * gust(S.nx) + (pg === 5 ? 0 : 40)) * dt; x = S.nx; y = 32 - 9 * m_sin(x * 0.045) + 2 * m_sin(T * 1.4); q = (m_floor(x * 0.11) + 30) % 3; sp([['.ppppppppp..', '.pggpgggpp..', 'ppppppppppp.', 'pgggpggggpp.', '.pppppppppp.', '.pggpgggpppp', '..pppppppp..'], ['pp..........', 'pggpppp.....', 'pppggggppp..', '.pggppppppp.', '.pppggggggpp', '..ppppppppp.', '.....pppp...'], ['.......pppp.', '...ppppgggp.', '.ppgggppppp.', '.ppppggggpp.', 'pggggppppp..', 'ppppppp.....', '.pp.........']][q], { p: M.pap, g: M.ink }, x - 6, y); } else if (pg === 5) { S.nw = (S.nw || 0) + dt; if (S.nw > 4) { S.nw = 0; S.nx = -14; } }
    skp = false;
    S.ky += clamp((sh === 5 && wdy > 0.4 && on(C2, 5) ? 0 : 60) - S.ky, -16 * dt, 30 * dt);
    if (S.ky < 58) { S.kt += dt * (0.55 + 0.9 * gust(80)); q = S.kt; x = 78 + 17 * m_sin(q); y = 22 + 9 * m_sin(q * 2) + S.ky; u = 0.5 + 0.45 * m_cos(q); var ca = m_cos(u), sa = m_sin(u); for (i = 0; i <= 26; i++) { var v = i / 26; zs(m_round(x + (92 - x) * v), m_round(y + (58 - y) * v + 7 * v * (1 - v) * 2), M.str); }
      zp([[x + sa * 8, y - ca * 8], [x + ca * 5.5 - sa * -1, y + sa * 5.5 - ca], [x - sa * 8, y + ca * 8], [x - ca * 5.5 + sa, y - sa * 5.5 - ca]], M.kt1); zp([[x + sa * 8, y - ca * 8], [x + ca * 5.5 + sa, y + sa * 5.5 - ca], [x, y]], M.kt2); for (i = 0; i < 13; i++) { q = i / 12; zr(x - sa * 8 - i * 1.1, y + ca * 8 + i * 0.35 + m_sin(T * 4 - i * 0.7) * q * 3, i % 4 === 3 ? 2 : 1, i % 4 === 3 ? 3 : 1, i % 4 === 3 ? M.sc2 : M.kt1); } }
    oy = SY; {
      if (on(A, 5)) { S.wt += dt; t = S.wt % 7; if (t < 2.4) { x = 50; q = m_round(m_sin(t * 8) * (t > 1.6 ? 0.6 : 0)); creepA(x + q, 43); for (i = 0; i < 11; i++) zo(x - i * 0.5 + 1, 46 - i * 0.8 + m_sin(T * 4 - i * 0.4) * i * 0.15, 2, 2, M.cat); }
        else if (t < 4) { u = (t - 2.4) / 1.6; x = 50 + 9 * u; y = 43 - 76 * u * (1 - u); if (u < 0.75) leapA(x, y - 4); else creepA(x, y); }
        else if (t < 5) { x = 59; creepA(x, 43); } else { x = 59 - 9 * (t - 5) / 2; walkA(x, 50, true); } A.q = x + 4; }
      if (on(C2, 5)) { q = gust(94) * m_min(1, C2.t); i = m_round(q * 3); x = 88 + i; if (q > 0.35) bush(x + 17, 47, -0.12, 0.02 * m_sin(T * 5), 9, 0.05); else bush(x + 17, 48, 0.5, -0.12, 7, 0.08); sp(BH, FB, x, 43); R(C2, x, 50); head('B', 'q', q > 0.2 ? 'wide' : blB, x - 3, 35, false); for (j = 0; j < 4; j++) zo(x + 13 + j, 45 - (q > 0.4 ? 1 : 0), 1 + m_round(q * 3), 1, j % 2 ? M.fs : M.fo); }
    }

    oy = 0;
    /* ---- six more pages ---- */
    var pt = Q[6], fg = Q[7], dp = G[8], hl = P[9], sl = G[10], li = Q[11];
    /* the tin under the eave: always there, catches whatever falls */
    zr(52, 46, 6, 5, M.tin); zr(51, 45, 8, 1, M.tn2); zr(53, 47, 1, 3, M.tn2);
    oy = SY; { /* partly: light pools cross the roofs; Biscuit follows the sun, Ink ambushes the shadow's edge */
      u = 50 + ((S.pcx + 23) % 96); q = u > 138 ? 80 : clamp(u - 9, 80, 95);
      if (on(C2, 6)) { x = C2.q - 4; var mvB = m_abs(q - x) > (S.shf ? 0.6 : 7); S.shf = mvB; if (mvB) { x += clamp(q - x, -9 * dt, 9 * dt); C2.q = x + 4; walkB(x, 50, q < x); } else loafB(x, 50, m_floor(S.pcx / 96) % 2 === 0); }
      if (on(A, 6)) { var ed = ((S.pcx + 48) % 96 + 96) % 96; t = ed - 58; if (t < -14 || t >= 16) S.pl = true; if (!S.pl) t = 99; /* the shadow's front reaches her at t = 0 */
        if (t > -14 && t < 0) { creepA(50 + (t > -5 ? m_round(m_sin(T * 8) * 0.6) : 0), 43); for (i = 0; i < 11; i++) zo(51 - i * 0.7, 46 - i * 0.6 + m_sin(T * 3 + i * 0.2) * i * 0.13, 2, 2, M.cat); }
        else if (t >= 0 && t < 6) { u = t / 6; leapA(50 + 5 * m_sin(u * PI), 39 - 72 * u * (1 - u)); }
        else if (t >= 6 && t < 16) { sideA(50, 0, true); if (m_sin(T * 5) > 0) { zo(60, 43, 4, 2, M.cat); zo(63, 44, 2, 2, M.cat); } }
        else sitA(50, 0, m_sin(T * 0.6) > 0.3 ? 1 : -1); }
    }
    /* fog: a 32 s visit. A pigeon flies in, feeds, sees Biscuit creeping, and is gone when he pounces. If the weather turns it leaves at once */
    u = S.fp; if (sh === 7 ? on(C2, 7) || u > 0 : u > 0) S.fp += dt; if (sh !== 7 && u > 0) { S.solo = true; if (u > 9.7 && u < 17) { S.fdx = u < 11.6 ? 6 : u < 13.4 ? 6 - m_floor((u - 11.6) / 0.3) : 0; S.fp = 17; } } if (S.solo && (S.fp > 21 || sh !== 7 && S.fp > 6.1 && S.fp < 7)) { S.fp = 0; S.solo = false; S.fdx = 0; } if (S.fp > 32) S.fp -= 32;
    S.fb = sh === 7 ? (S.solo ? 0 : S.fp) : S.fb + dt;
    { t = S.fb;
      if (on(C2, 7)) { x = 96;
        if (t < 0.5 || t >= 6.5 && t < 11.5 || t >= 25.5) loafB(96, 50, false);
        else if (t < 6.5) { x = t < 3.5 ? 96 - 15 * (t - 0.5) / 3 : 81 + 15 * (t - 3.5) / 3; walkB(x, 50, t < 3.5); }
        else if (t < 18.6) { u = clamp((t - 11.5) / 5, 0, 1); x = 96 - 4 * (m_floor(u * 4) + smooth01(u * 4 % 1, 0.4, 1)) / 4; walkB(x, 50, true, 'open'); }
        else if (t < 19.25) { u = (t - 18.6) / 0.65; x = 92 - 16 * u; walkB(x, 50 - m_round(26 * u * (1 - u)), true); }
        else if (t < 22.5) { x = 76; bush(x + 14, 49, 0.1, 0.42, 7, 0.2); faceB(x, 36, FB, t > 19.4 && t < 21.4 ? 1 : 0, t % 1.9 < 0.2 ? 'shut' : 'open', 64); }
        else { x = 76 + 20 * (t - 22.5) / 3; walkB(x, 50, false); }
        C2.q = x + 4; }
      if (on(A, 7)) sitA(58, 0, t > 7 && t < 22 ? 2 : m_sin(T * 0.3) > 0.7 ? -1 : 1);
    }
    if (S.bt8 < 9 || pg === 8 && dp > 0.6) S.bt8 += dt * (pg === 8 ? 1 : 1.5); if (S.bt8 > 11) S.bt8 = 0; t = S.bt8; var btx = 52 + t * 8.5, bty = m_round(m_max(50, ridgeY(m_min(127, btx + 4)) - 1) + m_sin(T * 3) * 0.7) + 5;
    { /* downpour: spouts, a flooded roof, a paper boat; one cat delighted, one not */
      if (on(C2, 8)) { q = clamp((btx - 88) / 14, -1, 1); u = m_abs(btx - 86) < 12; y = u && m_sin(T * 6) > 0 ? 1 : 0; bush(96, 49, 0.1, 0.42 + 0.1 * m_sin(T * 3), 7, 0.2); faceB(82, 36 - y, FB, m_round(q), u ? 'happy' : T % 3.7 < 0.3 ? 'shut' : 'open', 64); }
      if (on(A, 8)) { faceA(62, 32, 0, T % 5 < 0.4 ? 'shut' : 'half', 1); tail(73, 49, 0.2, 0.05, 1, 8, 0, M.cat, 0.3); }
    }
    oy = 0; t = S.bt8; if (dp > 0.02) { u = smooth01(dp, 0.2, 1); for (x = 48; x < W; x++) { y = m_round(m_max(56, ridgeY(x) + 4) + 0.8 * m_sin(x * 0.3 - T * 5) + (1 - u) * 14); for (j = y; j < 64; j++) zs(x, j, j === y || m_sin(x * 0.3 + j * 1.7 - T * 6) > 0.94 ? M.wt2 : M.wt1); } }
      if (btx < 128) { bty += m_round(14 * (1 - smooth01(t, 0, 1.2)) + 14 * (1 - smooth01(dp, 0.2, 1))); sp(['.....rr...', '.....rrr..', '.....p....', '....ppp...', 'p..ppppp..p', 'ppqqqqqqqpp', '.ppppppppp.', '..ppppppp..'], { p: M.bo1, r: M.bo2, q: M.bo3 }, btx - 1, bty - 5); }
    oy = SY; if (S.pf) { S.px += 30 * dt; S.pv += 130 * dt; S.py += S.pv * dt; if (S.py > 70) { S.po = -1; S.pf = 0; } } else if (S.po >= 0 && !on(C2, 9) && !on(C2, 27)) { S.pf = 1; S.pv = -34; } /* he tips the pot off and it tumbles down the roof */
    if (on(C2, 9)) { /* hail: Biscuit wears a flowerpot that comes sailing over the roofs */
      q = S.png > 0 ? 1 : 0; S.png = m_max(0, (S.png || 0) - dt); if (!S.pf && (S.po >= 0 || C2.t > 0.6)) S.po = m_min(90, S.po < 0 ? 0 : S.po + dt); u = S.pf ? 0 : clamp(S.po / 0.8, 0, 1);
      if (u < 1) sitB(94, 50, false, false); else { bush(108, 49, 0.1, 0.42, 7, 0.05); faceB(94, 36, FB, 0, T % 3.1 < 0.25 ? 'shut' : 'open', 64); }
      if (!S.pf) { S.px = 94 + 42 * (1 - u); S.py = 25 - 26 * (1 - u) * (1 - u) - q; } }
    if (on(C2, 27)) { S.po = m_max(S.po, 0); S.png = 0; loafB(94, 50, false); if (!S.pf) { S.px += clamp(90 - S.px, -12 * dt, 12 * dt); S.py += clamp(32 + (m_sin(T * 0.9 + 2) > 0 ? 1 : 0) - S.py, -20 * dt, 14 * dt); } }
    if (on(A, 9)) { if (C2.go && C2.q < 84) sideA(50, 0, true); else { S.ct = (S.ct || 0) + dt; t = S.ct % 9; /* Ink chases a hailstone out; it bounces back under him; chases it home; it rolls off again */
        var hx9 = t < 3.5 ? 72 + 16 * t / 3.5 : t < 5 ? 88 - 34 * (t - 3.5) / 1.5 : t < 8 ? 54 : 54 + 18 * (t - 8), hy9 = 48 - (t >= 5 && t < 8 ? 3 : 7) * m_abs(m_sin(t * 2.8)), fl9 = t >= 4.3 && t < 8.3, dr9 = S.ct < 0.875;
        if (dr9) { hx9 = 76; u = (S.ct - 0.175) / 0.7; hy9 = 44 - 50 * (1 - u * u); }
        x = t < 3.5 ? 46 + 16 * t / 3.5 : t < 5 ? 62 : t < 8 ? 62 - 1.2 * (t - 5) : 58.4 - 12.4 * (t - 8); u = t < 5 ? (t - 3.5) / 1.5 : t - 8; if (dr9) sideA(50, 0, true); else if (u > 0 && u < 1) leapA(x, 39 - 56 * u * (1 - u), fl9); else if (t > 5) sideA(x + 3, 0, false); else walkA(x, 50, false); A.q = m_max(50, A.q); S.h9 = [hx9, hy9]; zr(hx9, hy9 - 1, 3, 3, M.hal); zs(m_round(hx9) + 2, m_round(hy9) + 1, M.ha2); } }
    else if (S.h9) { S.hb.push({ x: S.h9[0], y: S.h9[1], vx: 34, vy: -30, n: 0, big: 1 }); S.h9 = null; } oy = 0;
    if (S.po >= 0) { x = m_round(S.px); y = m_round(S.py); zr(x + 4, y - 3, 9, 2, M.pt1); zr(x + 3, y - 1, 11, 3, M.pt1); zr(x + 2, y + 2, 13, 2, M.pt1); zr(x + 1, y + 4, 15, 3, M.pt2); zr(x + 4, y - 3, 2, 6, M.pt2); }
    S.hp = clamp(S.hp + dt * (pg === 9 && hl > 0.1 ? 0.05 : -0.08), 0, 1);
    if (S.hp > 0.02) for (i = 0; i < 46 * S.hp; i++) { x = i % 4 === 0 ? 47 + hsh(i) * 13 : 48 + hsh(i) * 74; y = ridgeY(x) + 2 + hsh(i + 50) * 10; if (i % 5 === 0) { x = 9 + hsh(i) * 37; y = 57; } zr(x, y, 2, 2, M.hal); zs(m_round(x) + 1, m_round(y) + 1, M.ha2); }
    if (hl > 0.02 && S.hb.length < 24 && rU() < dt * 14 * hl) S.hb.push({ x: rR(2, 126), y: rR(-20, -2), vx: rR(-6, 2), vy: rR(70, 90), n: 0, f: rU() < 0.75 });
    S.hb = S.hb.filter(function (b) { b.vy += 150 * dt; b.x += b.vx * dt; b.y += b.vy * dt; var g = b.x < 55 ? 15 + m_abs(b.x - 27.5) * 0.95 : ridgeY(clamp(b.x, 0, 127)) - 1; if (b.x < 55 && b.n > 0 && b.x > 52) g = 56; if (b.f === false) g = 58 + b.x % 4; if (!b.big && S.po > 0.8 && !S.pf && b.x > 94 && b.x < 111 && b.n === 0) g = 21;
      if (b.y >= g && b.vy > 0) { if (g === 21) S.png = 0.25; b.y = g; b.n++; b.vy *= -0.42; if (b.big) b.vy = m_min(b.vy, -28); else b.vx = b.vx * 0.5 + (b.x < 27 ? -1 : b.x < 55 ? 1 : b.x > 104 ? 1 : rR(-1, 1)) * rR(8, 20); if (b.n > 3 && !b.big) return false; } if (b.y > 66 || b.x < -3 || b.x > 130) return false; if (!off || b.n) { zr(b.x, b.y - (b.big || 0), 2 + (b.big || 0), 2 + (b.big || 0), M.hal); zs(m_round(b.x) + 1, m_round(b.y) + 1, M.ha2); } return true; });

    /* sleet: slush, icicles, one careful cat and one sliding cat */
    S.slu = clamp(S.slu + dt * (pg === 10 ? (P[10] > 0.12 ? 0.08 : 0) : -0.08), 0, 1);
    if (S.slu > 0.03) {
      q = S.slu; for (x = 0; x < W; x++) { u = q * (2.2 + 2 * m_sin(x * 0.17 + 1) + 1.4 * m_sin(x * 0.41)); y = m_round(ridgeY(x)); if (u > 0.4) for (j = 0; j < u + 1; j++) zs(x, y - 1 + j, j > u - 0.6 ? M.sl2 : M.sl1); u = q * (3 + 2.4 * m_sin(x * 0.11 + 4)); for (j = m_round(64 - u); j < 64; j++) zs(x, j, M.sl2); }
      t = (S.slt = (S.slt || 0) + dt) % 10; u = t < 4 ? 0 : (t - 4) * (t - 4) * 1.1; if (u < 14) for (x = 0; x < 20; x++) { y = 54 + u + (1 - q) * 12 + m_sin(x * 0.7) * 0.8; for (j = 0; j < 4 - m_abs(x - 10) * 0.2; j++) zs(66 + x, m_round(y + j), j > 2 ? M.sl2 : M.sl1); }
      for (i = 0; i < 12; i++) { x = [1, 4, 9, 14, 19, 24, 31, 36, 41, 46, 51, 54][i]; y = m_min(43, m_round(21.5 + m_abs(x - 27.5) * 0.95)); u = m_round(q * [6, 4, 3, 5, 3, 4, 3, 4, 6, 3, 5, 6][i]); zr(x, y, 2, m_max(0, u - 1), M.ice); zr(x, y, 1, u, M.ice); }
    }
    oy = SY; {
      if (on(A, 10)) sideA(57, 0, false);
      if (on(C2, 10)) { S.bs = (S.bs || 0) + dt; t = S.bs % 13; if (t < 5) { x = 81 + 13 * t / 5; walkB(x, 50, false); } else if (t < 5.7) { x = 94 + 2 * m_sin((t - 5) * 9); walkB(x, 50 - m_round(3 * m_sin((t - 5) / 0.7 * PI)), false); } else if (t < 8.5) { u = (t - 5.7) / 2.8; x = 94 - 13 * (1 - (1 - u) * (1 - u)); bush(x + 17, 48, -0.6, 0.1, 7, 0.2); sp(BH, FB, x, 43); R(C2, x, 50); head('B', 'q', 'wide', x - 3, 35, false); for (i = 0; i < 3; i++) zo(x - 2 - i * 2, 49 - (m_sin(T * 7 + i) > 0 ? i : 0), 2, 1, M.sl1); } else { x = 81; sitB(x, 50, false, t > 12); } C2.q = x + 4; }
    }
    { /* lightning: two outlines, fur on end */
      q = m_min(1, S.flh); var pf = 1 + m_round(q * 1.3), lk = S.fla > 1.5 && S.fla < 4.6;
      if (on(A, 11)) { for (i = 0; i < 13; i++) { u = i / 12; ze(65 + 7 * m_sin(m_min(1, u * 1.5) * PI / 2) - 2.5 * u * u + 1.2 * u * m_sin(T * 0.8), 49 + oy - 18 * u * u - 2 * u, 0.9 + (0.7 + pf * 0.45) * m_sin(PI * m_pow(u, 0.8)), 1.1, M.cat); } sp(AB, M.cat, 56, 37); if (S.fla > 2.2 && S.fla < 5.6) head('A', 'f', S.fla < 2.45 ? 'shut' : 'wide', 56, 24); else head('A', 'f', 'back', 56, 24); for (j = 1; j < 10; j += 2) { u = j > 5 ? 2 : j > 3 ? 1 : 0; zo(60 - pf - u, 40 + j, pf, 1, M.cat); zo(65 + u, 40 + j, pf, 1, M.cat); } }
      if (on(C2, 11)) { x = 79; if (lk) { bush(93, 49, 0.1, 0.42, 7, 0.02); faceB(79, 36, FB, 0, S.fla > 1.8 ? 'wide' : 'shut', 64); } else backB(x, 50, S.flh > 0.2 ? -1 : 0); for (j = 0; j < 9; j += 2) { zo(x - pf + (j < 2 ? 1 : 0), 41 + j, pf + 1, 1, M.fo); zo(x + 16 - (j < 2 ? 1 : 0), 41 + j, pf + 1, 1, M.fo); } }
    }

    oy = 0;
    /* storm: a lost umbrella cartwheels over the roofs */
    if (S.ux > 175 && pg === 4 && sto > 0.6) S.ux = -14;
    if (S.ux < 150) {
      S.ux += dt * (pg === 4 ? 13 : 45); x = S.ux; y = 42 - 13 * m_abs(m_sin(x * 0.034 + 0.5)) - 16 * gs(x, 27, 26); q = S.ux * 0.075; var cs = m_cos(q), sn = m_sin(q);
      for (j = -12; j <= 12; j++) for (i = -12; i <= 12; i++) { var lx = i * cs + j * sn, ly = -i * sn + j * cs, r = lx * lx + ly * ly; if (ly < 1 && r < 125) zs(x + i, y + j, m_abs(lx) < 3.2 * m_sqrt(1 - r / 140) + 0.4 || m_abs(lx) > 8 ? M.um3 : M.um1); else if (m_abs(lx) < 0.75 && ly >= 0 && ly < 11 || ly > 9.5 && ly < 11.3 && lx > -0.7 && lx < 3.5) zs(x + i, y + j, M.pp); }
    } else S.ux += dt * 13;
  },
  post: function (k, S, M) {
    var T = S.T, Q = S.W, P = S.P, G = S.G, w3 = k.w3, ra = P[2], sno = P[3], sto = P[4], wet = m_min(1, G[2] + G[4] + G[8] + 0.7 * G[10]), off = W3.strip, i, j, x, y, u, a, q, gold = C('#ffc878'), wfl = WFLOOR = m_min(WFLOOR, w3[0] + 0.27 * w3[1] + 0.24 * w3[2]), wht = C('#ffffff'), shn = C(hx(m3(['#e4fafc', '#5c90a0', '#4c78a4'], w3))), shf = C(hx(m3(['#7898b8', '#16303c', '#0c1830'], w3))), dk = 1 - w3[0], HR = S.H, sh = S.pg; if (Q[0] + Q[5] + Q[6] > 0.02) pins(k, S, M.sky, 50, 12, 34, '#ffffff');
    if (dk > 0.02) { /* low light from behind: it rakes over the ridge, cats and chimneys throw long shadows on the tiles; the sheets nearest us stay dark */
      u = 0; for (i = 0; i < 12; i++) u += Q[i] * (RAKE[i][0] * w3[1] + RAKE[i][1] * w3[2]); q = w3[2] > 0.5 ? 80 : 74 - 8 * Q[9] + (2 + 8 * Q[9]) * w3[0]; u *= 1 - smooth01(S.dn, 0.2, 0.8); u *= w3[2] > 0.5 ? smooth01(w3[2], 0.7, 1) : 1 - smooth01(w3[2], 0, 0.3);
      if (u > 0.02) { var oc = S.oc = S.oc || new Uint8Array(W), lc = m3(['#ffd890', '#ffb060', '#8ca4f0'], w3), sl2 = w3[2] > 0.5 ? 0.035 : 0.075; for (x = 0; x < W; x++) { oc[x] = 0; for (y = 44; y < 50; y++) if (DD[B[pI(x, y)]] > 4.15) oc[x]++; if (x < 49 || x > 114 || x === 104) oc[x] = 6; }
        for (y = 51; y < 64; y++) for (x = 44; x < W; x++) { i = B[pI(x, y)]; if (i !== M.r4 && i !== M.tl && i !== M.sn1 && i !== M.sn2) continue; j = q + (x - q) / (1 + (y - 50) * sl2); a = (oc[clamp(m_floor(j), 0, 127)] + oc[clamp(m_floor(j) + 1, 0, 127)]) / 12; a = (1 - m_min(1, a * 1.3)) * u * (1 - (y - 50) / 19) * m_max(0, 1 - m_abs(x - q) / 62); pd2(x, y, 9, lc, a * (i === M.tl || i === M.sn1 ? 0.72 : 0.42)); } }
    }
    /* a rainbow only after rain, once the sun is back */
    if (k.rain) { S.wasWet = true; S.wetAgo = 0; } else if (S.wasWet && (S.wetAgo += k.dt) > 120) S.wasWet = false;
    if (k.rain) ; else if (S.wasWet && k.snow) S.wasWet = false; else if (S.wasWet && (S.wi === 0 || S.wi === 5 || S.wi === 6)) { S.wasWet = false; if (w3[0] > 0.6 && S.dn > 0.7) S.rbt = 0; }
    if (S.rbt >= 0) { S.rbt += k.dt; var gone = S.rbt > 97 || !(S.wi === 0 || S.wi === 5 || S.wi === 6) || w3[0] < 0.6; if (gone) S.rbv = m_max(0, (S.rbv || 0) - k.dt * 0.3); else S.rbv = smooth01(S.rbt, 3, 8) * (1 - smooth01(S.rbt, 85, 95)); a = S.rbv * (1 - w3[2]) * 0.62; if (gone && S.rbv <= 0) S.rbt = -1; if (a > 0.01) for (y = 6; y < 52; y++) for (x = 20; x < 128; x++) { u = m_sqrt((x - 84) * (x - 84) + (y - 66) * (y - 66)) - 46; if (u >= 0 && u < 12) pd2(x, y, 0.5, RBW[m_floor(u / 2)], a * (x < 62 && y < 18 ? 0.5 : 1)); } }
    /* a few drops first, then more and more */
    function drop(v, i, n) { return clamp(v * n * 1.08 - (i * 7) % n, 0, 1); }
    function lamp(cx, cy, r, a, col, d) { col = C(col); for (var y = -r; y <= r; y++) for (var x = -r; x <= r; x++) { var u = x * x + y * y; if (u < r * r) pd2(cx + x, cy + y, d, col, a * (1 - m_sqrt(u) / r)); } }
    var nl = 0.5 * (1 - 0.6 * w3[0]) + 0.12 * dk; for (i = 0; i < RCW.length; i++) if (S.lt > i) lamp(RCW[i][0] + 1, RCW[i][1] + 2, 6, nl * m_min(1, S.lt - i), '#ff9848', 3.4);
    if (S.lm > 0.03) { lamp(27, 40, 17, 0.7 * S.lm, '#fff0b0', 3.7); warm(27, 47, 38, 0.13 * S.lm * (1 - 0.5 * w3[0]), '#ff9440'); }
    if (S.cd > 0.03) { lamp(26, 45, 22, 0.95 * S.cd * (0.95 + 0.05 * m_sin(T * 2.9)), '#ffd078', 3.7); lamp(26, 45, 19, 0.24 * S.cd, '#ffb070', 3.805); warm(27, 47, 20, 0.16 * S.cd, '#ff9840'); }
    if (wet > 0.05) {
      q = smooth01(wet, 0.3, 1); a = q * m_max(1.2 * S.lm, 0.6 * S.cd) * (1 - G[8]);
      for (y = 51; y < 64; y++) for (x = 4; x < 124; x++) { i = B[pI(x, y)]; if (i !== M.r4 && i !== M.tl) continue; u = m_sin(y * 2.1 + m_sin(x * 0.12 + T * 0.7) * 1.6 + T * 1.5); if (u < -0.2) continue; if (x < 52 && y > 57) pd2(x, y, 9, gold, a * (0.3 + 0.4 * u) * (1 - m_abs(x - 27) / 26)); else if (x > 54) pd2(x, y, 9, shn, q * (0.12 + 0.3 * u) * (1 - (y - 50) / 18) * (0.6 + 0.4 * m_sin(x * 0.09 - T * 0.4))); }
      if (dk > 0.05) for (i = 0; i < RCW.length; i++) if (S.lt > i && RCW[i][0] > 54) for (y = 52; y < 64; y++) { u = m_sin(y * 1.9 - T * 2 + i); j = B[pI(RCW[i][0] + 1, y)]; if (u > -0.3 && (j === M.r4 || j === M.tl)) for (x = 0; x < 3; x++) pd2(RCW[i][0] + x + (u > 0.6 ? 1 : 0), y, 9, '#ffb050', dk * q * m_min(1, S.lt - i) * (0.55 + 0.3 * u) * (1 - (y - 51) / 17)); }
      [[0, 43, 60], [54, 43, 53], [109, 52, 63]].forEach(function (g, n) { for (y = g[1]; y < g[2]; y++) for (i = 0; i < 2; i++) { u = m_sin(y * 0.75 - T * 13 + n * 2 + i * 0.7); pd2(g[0] + i, y, 9, u > 0.1 ? '#f4fcff' : '#a4d4ec', q * (0.72 + 0.2 * u)); } for (i = 0; i < 3; i++) { u = (T * 1.6 + i / 3) % 1; pd2(g[0] - 1 - u * 5, g[2] - 1 - 10 * u * (1 - u), 9, wht, q * (1 - u)); pd2(g[0] + 2 + u * 5, g[2] - 1 - 10 * u * (1 - u), 9, wht, q * (1 - u)); }
        for (y = g[2]; y < 64; y++) { u = m_sin(y * 1.2 - T * 6 + n); pd2(g[0] + (y - g[2]) * 0.5 + (u > 0 ? 1 : 0), y, 9, '#d8f2ff', q * (0.45 + 0.25 * u)); } });
      if (!off && ra > 0.4) for (i = 0; i < 4; i++) { u = (T * 0.16 + i * 0.29) % 1; x = [21, 24, 34, 39][i]; y = 32 + 23 * (u < 0.4 ? u * 0.5 : u < 0.6 ? 0.2 + (u - 0.4) * 2 : 0.6 + (u - 0.6)); pd2(x, y, 3.7, wht, q * 0.9); pd2(x, y + 1, 3.7, '#e0f4ff', q * 0.9); pd2(x, y - 1, 3.7, wht, q * 0.4); }
    }
    if (Q[3] > 0.05) { warm(115, 44, 17, 0.28 * Q[3], '#ff7838'); warm(120, 20, 9, 0.22 * Q[3], '#ff9048'); }
    FRONT(S, M, w3, T);
    /* ---- the six newer pages ---- */
    var pt = Q[6], fg = Q[7], dp = G[8], hl = P[9], sl = G[10], li = Q[11], nt = w3[2], o3, c1, c2, c3, m;
    if (pt > 0.03) { /* cloud shadows slide over the city, sun pools between */
      for (x = 0; x < W; x++) { for (y = 16; y < 64; y++) { u = ((x - S.pcx + (y - 40) * 0.45) % 96 + 96) % 96 / 96; a = smooth01(u, 0, 0.14) * (1 - smooth01(u, 0.36, 0.52)); q = 1 - pt * a * 0.3; var wm = pt * smooth01(u, 0.54, 0.7) * (1 - smooth01(u, 0.82, 0.99)) * (0.17 - 0.07 * nt); m = DD[B[pI(x + 0, y)]]; if (m < 0.95) continue; o3 = (y * W + x) * 3; if (m > 4.7) { fb[o3] *= 0.55 + 0.45 * q; fb[o3 + 1] *= 0.55 + 0.45 * q; fb[o3 + 2] *= 0.7 + 0.3 * q; continue; } fb[o3] = fb[o3] * q + (255 - fb[o3]) * wm; fb[o3 + 1] = fb[o3 + 1] * q + (232 - fb[o3 + 1]) * wm; fb[o3 + 2] = fb[o3 + 2] * (q + (1 - q) * 0.4) + (150 - fb[o3 + 2]) * wm; } }
    }
    if (fg > 0.03) { /* fog: distance eats things, a low sea hides the ridge, slow openings */
      c1 = m3(['#f2f4f4', '#dcb08c', '#5c5048'], w3); q = smooth01(fg, 0, 1);
      for (x = 0; x < W; x++) { var gp = 0.5 + 0.5 * m_sin(x * 0.045 - T * 0.16), lv = 42.5 + 2.6 * m_sin(x * 0.05 + T * 0.22) + 1.6 * m_sin(x * 0.11 - T * 0.31) - (x < 56 ? 0 : 2), hi = 30 + 7 * m_sin(x * 0.038 + T * 0.13);
        for (y = 8; y < 64; y++) { m = DD[B[pI(x, y)]]; a = m < 0.05 ? 0 : m < 0.9 ? 0.5 : m < 1.5 ? 0.3 + 0.65 * gp : m < 2.7 ? 0.22 + 0.55 * gp : 0.08; u = (y - hi) / 9; if (m < 3.05 && u > 0) a = m_max(a, m_min(0.8, u * 0.5) * (1 - 0.4 * gp)); u = (y - lv) / 7; if (u > 0 && (x > 50 || y > 56)) a = m_max(a, m_min(0.95, u) * (y > 54 ? 1 - (y - 54) * 0.02 : 1)); if (m > 4.95 && m < 5.04 && x > 74) a *= y < 47 ? 0.12 : 0.45; if (a > 0.02) { a *= q; o3 = (y * W + x) * 3; fb[o3] += (c1[0] - fb[o3]) * a; fb[o3 + 1] += (c1[1] - fb[o3 + 1]) * a; fb[o3 + 2] += (c1[2] - fb[o3 + 2]) * a; } } }
      lamp(27, 44, 34, 0.34 * q * S.lm * (0.5 + 0.5 * nt), '#ffd898', 9);
    }
    u = S.fp; if (u > 1 && u < 21) {
      var fc = { n: '#6474a4', o: '#f07868', f: '#f07868', b: nt > 0.5 ? '#c4cce8' : '#b8c4dc', w: nt > 0.5 ? '#8c98cc' : '#7484b0' }, fb1 = function (g, X, Y, fl, a, d) { X = m_round(X); Y = m_round(Y); for (var j = 0; j < g.length; j++) for (var n = g[j].length, i = 0; i < n; i++) { var h = g[j].charAt(fl ? n - 1 - i : i); if (h !== '.') pd2(X + i, Y + j, d, fc[h], a); } };
      if (u < 6) { q = (u - 1) / 5; fb1(PF[flap(u * 0.8)], 130 - 120 * q, 24 - 7 * m_sin(q * PI), false, 0.3 * smooth01(fg, 0, 0.5), 0.8); } /* another one, far back, passes behind the towers */
      if (u > 7) { var X = 80, Y = 41;
        if (u < 9.7) { q = (u - 7) / 2.7; X = 78 + 53 * (1 - q) * (1 - q); Y = 40 - 24 * (1 - q) * (1 - 0.35 * q); fb1(u > 9.15 ? PFB : PF[flap(u)], X, Y, false, 1 - fg * 0.75 * (1 - smooth01(q, 0.1, 0.75)), 5); }
        else if (u < 16.6) { q = u < 11.6 ? 0 : u < 13.4 ? (u - 11.6) / 1.8 : 1; X = 80 - 6 * m_floor(q * 6) / 6; var pt2 = u < 11.6 ? u - 9.9 : u - 13.6; var wlk = q > 0 && q < 1; var gr = !wlk && pt2 > 0 && pt2 % 0.8 < 0.4 && pt2 < (u < 11.6 ? 1.5 : 2.2) ? PECK : PIG; if (wlk) { var od = m_floor(q * 6) % 2; gr = PIG.map(function (l, j) { return j < 3 && od ? l.slice(1) + '.' : j === 8 ? (od ? '....f..f...' : '.....ff....') : l; }); if (od) gr[2] = 'nnn........'; } fb1(gr, X, Y, false, 1, 5); }
        else if (u < 17.2) fb1(PIG, 74 + (S.fdx || 0), 41, true, 1, 5);
        else if (u < 17.5) fb1(PFC, 74 + (S.fdx || 0), 41, true, 1, 5);
        else { q = (u - 17.5) / 3; X = 73 + (S.fdx || 0) * (1 - q) + 58 * (0.1 * q + 0.9 * q * q); Y = 40 - 29 * (1 - (1 - q) * (1 - q) * (1 - q) * (1 - q)); if (q < 1) { fb1(PF[flap(u - 17.5)], X, Y, true, 1 - 0.55 * smooth01(q, 0.45, 1) * fg, 5.5); if (u < 17.95) { pd2(X + 7, Y + 8, 5.5, fc.f, 1); pd2(X + 7, Y + 9, 5.5, fc.f, 1); pd2(X + 9, Y + 8, 5.5, fc.f, 1); pd2(X + 9, Y + 9, 5.5, fc.f, 1); } } }
      }
    }
    if (dp > 0.03 || P[8] > 0.01) { /* spouts, jets, crowns, straight sheets of water */
      q = smooth01(dp, 0.2, 1); c1 = C('#f0fcff'); c1 = m3(['#f0fcff', '#98c4b8', '#6c9c98'], w3); c2 = m3(['#a8d8dc', '#4c8078', '#305c5c'], w3);
      for (y = 42; y < 54; y++) for (x = 49; x < 62; x++) { u = m_abs(x - 55); if (y < 46 ? u < 1.5 : u > 3.5 && u < 5.5 + (y > 51 ? 1 : 0)) pd2(x, y, 9, m_sin(y * 0.5 - T * 13) > 0.6 ? c1 : c2, q * (y < 46 ? 0.9 : 0.7)); }
      for (i = 0; i < 22; i++) { u = i / 22; x = 114 - 9 * u; y = 44 + 12 * u * u; for (j = 0; j < 2; j++) pd2(x, y + j, 9, m_sin(i * 0.8 - T * 12 + j) > 0 ? c1 : c2, q * 0.85); }
      for (i = 0; i < 12; i++) { u = (T * 1.1 + hsh(i)) % 1; j = m_floor(T * 1.1 + hsh(i)); x = 50 + hsh(i * 7 + j * 3.3) * 74; y = i % 3 ? m_max(57, ridgeY(x) + 6) : ridgeY(x); m = m_round(1 + u * 3); a = q * (1 - u); pd2(x - m, y - 1 - (u < 0.6 ? 1 : 0), 9, c1, a); pd2(x + m, y - 1 - (u < 0.6 ? 1 : 0), 9, c1, a); pd2(x, y - 2, 9, c1, a * 0.8); }
      if (!off && P[8] > 0.01) { S.rn8 = (S.rn8 || 0) + k.dt * 95; for (x = 0; x < W; x++) { a = 0.3 * P[8] * m_max(0, m_sin(x * 0.17 + T * 0.5) + 0.6 * m_sin(x * 0.43 - T * 0.3)); if (a > 0.02) for (y = 6; y < 50; y++) pd2(x, y, 3, c2, a * m_min(1, (y - 5) / 12)); } for (i = 0; i < 44; i++) { a = drop(P[8], i, 44); if (a <= 0) continue; y = (S.rn8 * (0.85 + 0.3 * hsh(i)) + hsh(i + 40) * 90) % 92 - 12; x = i * 2.95 + hsh(i + 9) * 2; if (y < 20 && x < 62) continue; for (j = 0; j < 11; j++) pd2(x, y - j, i % 4 ? 3.4 : 4.9, i % 3 ? c2 : c1, a * 0.6 * (1 - j / 13)); } }
    }
    if (sl > 0.02 || P[10] > 0.01) { /* drips into the tin, wet flakes that never quite make it as snow */
      for (i = 0; i < 6; i++) { u = (T * 0.55 + i * 0.37) % 1.4; if (u > 1) continue; x = [54, 1, 9, 46, 36, 19][i]; y = [44, 48, 44, 44, 35, 34][i]; pd2(x, y + (i ? 14 : 2) * u * u, 9, '#e8f8ff', sl); if (i === 0 && u > 0.8) { pd2(52, 43, 9, '#e8f8ff', sl); pd2(57, 43, 9, '#e8f8ff', sl); } }
      if (!off) { S.rn10 = (S.rn10 || 0) + k.dt * 26; for (i = 0; i < 26; i++) { a = drop(P[10], i, 26); if (a <= 0) continue; y = (S.rn10 * (0.8 + 0.5 * hsh(i)) + hsh(i + 40) * 80) % 80 - 8; x = i * 5.2 - 6 + hsh(i + 9) * 4 + y * 0.3; j = i % 3 ? 3.4 : 9; pd2(x, y, j, '#f4f8fc', a * 0.95); pd2(x + 1, y, j, '#d4dce8', a * 0.85); if (i % 2) { pd2(x - 1, y - 2, j, '#c8d4e4', a * 0.6); pd2(x - 1, y - 1, j, '#c8d4e4', a * 0.7); } else pd2(x, y + 1, j, '#f4f8fc', a * 0.8); } }
    }
    /* dry lightning, far away: a slow bloom behind the skyline at most every 6 s */
    /* the flash is the shared storm's; the cats' start holds a moment after each burst */
    q = S.sfr.on ? li * S.sfr.flash : 0; if (S.sfr.nb !== S.fln) { S.fln = S.sfr.nb; if (S.sfr.nb) S.fla = 0; } S.fla += k.dt; S.flh = m_max(q, (S.flh || 0) - k.dt / 1.6); S.flx = S.sfr.fx;
    if (q > 0.02 && !off) { c1 = m3(['#fff0dc', '#ffd0b0', '#d8c8ff'], w3); c2 = m3(['#ff9cc8', '#c0505c', '#7c4c9c'], w3); for (y = 0; y < 54; y++) for (x = 0; x < W; x++) { m = DD[B[pI(x, y)]]; if (m > 2.5) continue; u = 1 - m_sqrt((x - S.flx) * (x - S.flx) + (y - 40) * (y - 40) * 2) / 74; if (u <= 0) continue; u *= 1 - 0.45 * (1 - smooth01(x, 40, 74)) * (1 - smooth01(y, 8, 26)); a = q * u * (m < 0.5 ? 1.15 : m < 0.8 ? 0.6 : 0.14); if (a > 0.9) a = 0.9; o3 = (y * W + x) * 3; q = m_min(1, u * 1.5); fb[o3] += (c2[0] + (c1[0] - c2[0]) * q - fb[o3]) * a; fb[o3 + 1] += (c2[1] + (c1[1] - c2[1]) * q - fb[o3 + 1]) * a; fb[o3 + 2] += (c2[2] + (c1[2] - c2[2]) * q - fb[o3 + 2]) * a; } }
    if (dk > 0.05 && !(S.bt8 >= 9 || S.bt8 <= 0.8)) { x = m_round(52 + S.bt8 * 8.5) + 3; y = m_round(m_max(50, ridgeY(m_min(127, x + 1)) - 1) + m_sin(T * 3) * 0.7) + 1; if (x < 127 && G[8] > 0.5) { pd2(x + 1, y, 9, '#fff4b0', dk); pd2(x + 1, y - 1, 9, '#ffc040', dk); warm(x + 1, y + 1, 15, 0.42 * dk, '#ff9838'); for (j = 1; j < 6; j++) pd2(x + (m_sin(T * 5 + j * 2) > 0 ? 1 : 0), y + 6 + j, 9, '#ffb858', dk * 0.5 * (1 - j / 7)); } } /* the paper boat carries a candle after sunset */
    /* somebody walks home through the far streets with a lantern */
    q = sh === 14 || sh === 15 || sh === 16 || sh === 22 || sh === 23; if (S.wlk > 0 || q) { S.wlk += k.dt * (q ? 1 : 2.4); if (S.wlk > 24) S.wlk = q ? 0.01 : 0; x = m_round(56 + S.wlk * 1.75); y = 48 - (m_sin(S.wlk * 7) > 0 ? 1 : 0); a = smooth01(S.wlk, 0, 1) * (1 - smooth01(S.wlk, 23, 24)); lamp(x + 2, 48, 6, 0.6 * a * dk, '#ffb050', 2.9); for (j = 0; j < 4; j++) { pd2(x, y - 1 + j, 2.9, '#0c0a14', a); pd2(x - 1, y - 1 + j, 2.9, '#0c0a14', a * (j ? 1 : 0)); } pd2(x + 2, y + 1, 2.9, '#fff0a0', a); }
    /* eyes catch the light at night */
    if (w3[2] > 0.3) for (y = 20; y < 58; y++) for (x = 8; x < 124; x++) { i = B[pI(x, y)]; if (i === M.fye || i === M.cey || i === M.fe || i === M.iey || i === M.eha || i === M.ehb) { c1 = i === M.fe || i === M.iey || i === M.ehb ? '#58c8ff' : '#c8ff50'; for (j = 0; j < 4; j++) { u = x + [-1, 1, 0, 0][j]; q = y + [0, 0, -1, 1][j]; o3 = B[pI(u, q)]; if (o3 !== i) pd2(u, q, 9, c1, 0.13 * w3[2]); } } }
    if (off) return;
    /* light accents only: a few long threads of rain, a few big flakes, a slow glow behind the skyline */
    if (sto > 0.05 && S.bo > 0.02) for (y = 12; y < 52; y++) for (x = 56; x < 128; x++) { a = 1 - m_sqrt((x - 92) * (x - 92) * 0.9 + (y - 36) * (y - 36) * 2.2) / 38; if (a > 0) pd2(x, y, 0.95, wht, a * 0.75 * S.bo); }
    if (ra > 0.05) for (x = 0; x < W; x++) { a = 0.42 * ra * ra * m_max(0, m_sin(x * 0.13 + T * 0.12) + 0.5 * m_sin(x * 0.31 - T * 0.07)); if (a > 0.02) for (y = 8; y < 40; y++) pd2(x + (y - 10) * 0.2, y, 0.65, shf, a * m_min(1, (y - 7) / 10) * (1 - (y - 8) / 32)); }
    if (ra + sto > 0.01) { S.rn += k.dt * (44 + 22 * sto); q = 0.12 + 0.5 * sto + k.wf * 0.2; u = m3(['#f4fcff', '#a8ccd8', '#7ca0c8'], w3); for (i = 0; i < 30; i++) { a = drop(ra + sto, i, 30); if (a <= 0) continue; y = (S.rn * (0.8 + 0.3 * hsh(i)) + hsh(i + 40) * 90) % 90 - 12; x = i * 4.9 - 6 + hsh(i + 9) * 4 + y * q; if (y < 18 && x < 62) continue; for (j = 0; j < 7; j++) pd2(x - j * q, y - j, 3.4, u, a * 0.62 * (1 - j / 9)); } }
    if (sno > 0.01) { while (S.fk.length < 30) S.fk.push({ x: rR(-10, 138), y: rR(-6, 66), d: rU(), ph: rR(0, 6) }); for (i = 0; i < 30; i++) { a = drop(sno, i, 30); q = S.fk[i]; q.y += (4 + q.d * 5) * k.dt; q.x += k.wf * 8 * k.dt; if (q.x > 134) q.x -= 146; if (q.y > 66) { q.y = -3; q.x = rR(-14, 134); } x = q.x + m_sin(T * 0.8 + q.ph) * 2.6; j = q.d > 0.5 ? 9 : 2.5; pd2(x, q.y, j, wht, a); if (q.d > 0.5) { pd2(x + 1, q.y, j, wht, a); pd2(x, q.y + 1, j, wht, a); pd2(x + 1, q.y + 1, j, '#dce8ff', a); } } }
  },
  ev: [{ id: 'mouse', mean: 700, dur: 9, night: true, ok: function (q) { return !q.snow && !q.storm && !q.rain && q.wind < 16 && (!q.o.page || q.o.page === 'clear' || q.o.page === 'partly'); }, draw: function (e, q) { var x = m_round(130 - m_min(1, e.p * 1.06) * 78), st = 0; pdsp(['.gg....', 'ggggg..', 'gggggtt'], { g: q.night ? '#c8b0f0' : '#8c6c94', t: '#f8a0a8' }, x, m_round(ridgeY(x + 3)) - 3 + (m_floor(x / 2) % 2 ? -1 : 0), false, 1, x > 71 ? 6 : 4.1); } },
    { id: 'airship', mean: 1300, dur: 30, night: true, ok: function (q) { return !q.rain && !q.snow && q.wind < 16 && (!q.o.page || q.o.page === 'clear' || q.o.page === 'partly'); }, draw: function (e, q) { var x = -22 + e.p * 98, y = 24 - m_round(m_sin(e.p * 3) * 3), a = env(e.p, 0.15, 0.8); pdsp(['a....bbbbbbbbb....', 'aaabbbbbbbbbbbbb..', '.abbccccccccccbbb.', 'aaabbbbbbbbbbbbb..', 'a....bbbbbbbbb....', '......ddwdwdd.....'], { a: '#d86478', b: q.night ? '#9870c0' : '#f0907c', c: '#ffd0a0', d: '#7a3c70', w: '#ffe890' }, x, y, false, a, 0.89); } }]
}));

/* 6 ---------------- Old Observatory ---------------- */
world({
  id: 'oldobservatory', cd: 2.4, bk: [13, 23, 33], bolts: [[30, 12], [52, 10]], spl: [[60, 112, 53, 60], [20, 60, 58, 62]], ud: 5.6, name: 'Old Observatory', how: 'The copper dome turns right round, its open slit throwing a slow beam across scalloped sky rings and wheeling star trails; rain shuts the dome and brings umbrellas up the path',
  mats: { sky: [0, '#f4fff0', '#ffe8a4', '#62c8ac'], s1: [0.5, '#dcf8e4', '#ffcc98', '#3aa090'], s2: [1, '#c0eeda', '#f2ac98', '#267c7c'], s3: [1.5, '#a4e2ce', '#dc8c96', '#1b6068'], s4: [2, '#8ad4c4', '#bc7090', '#144a58'], cloud: [2.3, '#f4fffa', '#ffdcc8', '#3c8c8c'], sun: [0.7, '#fff2b0', '#fff4c0', '#eaf8dc', { g: 0 }],
    h1: [3, '#66c0ac', '#9c5888', '#123f4e'], h2: [4, '#48a898', '#7c457e', '#0f3444'], wall: [4.6, '#f0f4dc', '#f4c0a4', '#4c9c94', { g: 0 }], wsh: [4.6, '#c4dcc8', '#cc8c90', '#2e7478', { g: 0 }], win: [4.7, '#fff0a8', '#ffe48c', '#ffd468', { e: 1, off: ['#7cc0b4', '#94587c', '#1c5660'] }],
    dome: [4.8, '#38a894', '#96507c', '#1f7a78', { g: 0 }], rib: [4.8, '#5cc4ac', '#b86c8c', '#38a094', { g: 0 }], slit: [4.8, '#fff8d0', '#fff0b0', '#ffe49a', { e: 1, off: ['#24786e', '#603060', '#0f4450'] }], tube: [5, '#e8a04c', '#e88c50', '#e0a860', { g: 0 }], tubl: [5, '#fff0c4', '#ffe8b0', '#fff0c0', { g: 0 }], h3: [5.5, '#30907f', '#603672', '#0b2838'], pine: [5.8, '#287c70', '#4e2c64', '#082030'], path: [5.5, '#a4dcc4', '#c07c94', '#2c6c70', { g: 0 }] },
  glow: { x: 84, y: 20, r: 70, c: ['#ffffff', '#fff4c0', '#c8ffd8'], s: [0.5, 0.6, 0.5] }, sh: [1.1, 0.75, 0.85], rc: '#f0fff6',
  build: function (M) {
    zr(0, 0, W, H, M.s4); var R = [[62, M.s3], [45, M.s2], [30, M.s1], [16, M.sky]], x, y, i;
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) { var d = m_sqrt((x - 84) * (x - 84) + (y - 20) * (y - 20)), m = M.s4; for (i = 0; i < 4; i++) if (d < R[i][0]) m = R[i][1]; B[pI(x, y)] = m; }
    zh(function (x) { return 47 - 6 * gs(x, 20, 16) - 7 * gs(x, 122, 14) - 2 * m_sin(x * 0.13); }, M.h1);
    zh(function (x) { return 58 - 9 * gs(x, 84, 40) - 2 * gs(x, 0, 20); }, M.h2);
    [[26, 14], [33, 18], [41, 12], [112, 13], [120, 17]].forEach(function (p) { pinez(p[0], 56, p[1], 4, M.h2); });
    /* main hall, small dome wing */
    zr(68, 38, 33, 14, M.wall); zr(90, 38, 11, 14, M.wsh); zr(66, 36, 37, 3, M.wsh); zr(52, 44, 16, 9, M.wall); zr(51, 43, 17, 2, M.wsh);
    [72, 78, 90, 95].forEach(function (x) { zr(x, 42, 3, 5, M.win); }); zr(83, 43, 4, 9, M.win); zr(56, 47, 3, 3, M.win); zr(62, 47, 3, 3, M.win);
    for (y = 0; y <= 6; y++) { i = m_round(m_sqrt(38 - y * y)); zr(59 - i, 42 - y, i * 2 + 1, 1, M.dome); }
    zh(function (x) { return 61 - 9 * gs(x, 84, 32) + 1 * m_sin(x * 0.1); }, M.h3);
    for (y = 52; y < H; y++) { var u = (y - 52) / 12, cx = 85 + m_sin(u * 4.2) * 9 * u - u * 8, w = 2 + u * 5; zr(cx - w / 2, y, m_round(w), 1, M.path); }
  },
  init: function (S) { S.a = -0.9; S.rr = 0; S.op = S.wr ? 0 : 1; S.tr = []; var r = rng(77), i, x, y; for (i = 0; i < 40; i++) S.tr.push([18 + i * 1.75 + r() * 1.2, r() * TAU, 0.45 + r() * 0.55, r()]); S.rot = 0;
    S.pr = new Float32Array(W * 50); S.pa = new Float32Array(W * 50); for (y = 0; y < 50; y++) for (x = 0; x < W; x++) { S.pr[y * W + x] = m_sqrt((x - 84) * (x - 84) + (y - 20) * (y - 20)); S.pa[y * W + x] = Math.atan2(y - 20, x - 84) / TAU * 256 + 256; } },
  dyn: function (k, S, M, cc) {
    var w = k.w3, x, y, i, j;
    /* sky sheets with scalloped cut edges, counter-rotating like clockwork */
    if (S.cl < 0.97) { S.rr += k.dt * 3.4; var R0 = [15, 29, 44, 61], mm = [M.sky, M.s1, M.s2, M.s3, M.s4], N = [10, 16, 22, 30]; for (y = 0, j = 0; y < 50; y++) for (x = 0; x < W; x++, j++) { i = pI(x, y); if (DD[B[i]] > 2.1) continue; var d = S.pr[j], q = 0; for (; q < 4; q++) { var e = d - R0[q]; if (e < -2.5) break; if (e < 2.5 && e < SIN8[((S.pa[j] + (q % 2 ? -1 : 1) * S.rr * (1.5 - q * 0.25)) * N[q]) & 255] / 127 * 2.2) break; } B[i] = mm[q]; } }
    if (w[2] < 0.99) ze(84, 20, 5.5 * (1 - w[2]) + 0.1, 5.5 * (1 - w[2]) + 0.1, M.sun);
    clouds(k, S, M.cloud, [[150, 31, 0.9, 1], [50, 14, 1, 1.4]]);
    var ln = m_sin(S.wv * 0.5) * (0.4 + k.wf * 1.3) + k.wf * 4 * (0.4 + S.st); pinez(5, 64, 26, 6, M.pine, ln); pinez(15, 66, 17, 5, M.pine, ln * 0.7); pinez(117, 66, 20, 6, M.pine, ln * 0.8);
    S.op += ((k.rain ? 0 : 1) - S.op) * (1 - m_exp(-k.dt * 0.8)); S.a += k.dt * 0.3 * (0.15 + 0.85 * S.op); if (S.op < 0.3) S.a += (m_round((S.a - 0.5) / TAU) * TAU + 0.5 - S.a) * k.dt * 0.6;
    var a = S.a, R = 15, cx = 84, cy = 36, sa = m_sin(a), ca = m_cos(a), op = S.op;
    if (op > 0.15 && ca > -0.25) { var L = 8 + 13 * op; zl(cx + sa * 10, cy - 9, cx + sa * L, cy - L * 0.92, M.tube, 3); zl(cx + sa * L, cy - L * 0.92, cx + sa * (L + 1), cy - L * 0.92 - 1, M.tubl, 3); }
    for (y = 0; y <= R; y++) { var hw = m_sqrt((R + 0.4) * (R + 0.4) - y * y); zr(cx - m_round(hw), cy - y, m_round(hw) * 2 + 1, 1, M.dome);
      for (i = 0; i < 9; i++) { var b = a + (i + 0.5) * TAU / 9; if (m_cos(b) > 0.05) zr(cx + m_sin(b) * hw, cy - y, m_cos(b) > 0.6 ? 2 : 1, 1, M.rib); }
      if (y > 1 && ca > 0) { var wd = 0.2 * op, x0 = m_round(cx + m_sin(a - wd) * hw), x1 = m_round(cx + m_sin(a + wd) * hw); if (op > 0.2) zr(x0, cy - y, m_max(2, x1 - x0 + 1), 1, M.slit); else zr(x0, cy - y, 1, 1, M.slit); } }
    if (op > 0.15 && ca > 0.1) { zl(cx + sa * 10, cy - 9, cx + sa * 13, cy - 12, M.tube, 3); }
    zr(cx - R - 1, cy, 2 * R + 3, 2, M.rib);
    strollers(k, S, M, [[40, 3, function (x) { return 62 - 8 * gs(x, 84, 32); }, 1], [92, -3.4, function (x) { return 62 - 8 * gs(x, 84, 32); }, 3], [122, 3.4, function (x) { return 62 - 8 * gs(x, 84, 32); }, 2]]);
  },
  post: function (k, S, M) {
    var y, a = clamp((0.1 - k.el) * 3, 0, 1) * (1 - S.cl), i, j; S.rot += k.dt * 0.045;
    /* beam from the open slit, sweeping round with the dome */
    var sn = m_sin(S.a), cs = m_cos(S.a), ba = S.op * (1 - S.cl) * (0.34 - 0.12 * k.w3[0]) * smooth01(cs, -0.5, 0.2), bc = C('#ffeeb0'); if (ba > 0.02) for (y = 0; y < 26; y++) { var t = (28 - y) / 28, xc = 84 + sn * (13 + t * 74), bw = 3 + t * 9; for (i = m_ceil(xc - bw); i <= xc + bw; i++) if (i >= 0 && i < W && DD[B[pI(i, y)]] < 2.35) { j = (y * W + i) * 3; var g = ba * (1 - m_abs(i - xc) / (bw + 1)) * (inZone(i, y) ? 0.6 : 1) * 1.3; fb[j] += (bc[0] - fb[j]) * g; fb[j + 1] += (bc[1] - fb[j + 1]) * g; fb[j + 2] += (bc[2] - fb[j + 2]) * g; } }
    if (a > 0.03) for (i = 0; i < 40; i++) { var q = S.tr[i], n = m_ceil(q[0] * q[2]), col = q[3] > 0.7 ? '#ffe8b0' : '#e4fff0'; for (j = 0; j < n; j++) { var an = q[1] + S.rot + j / q[0], x = 84 + m_cos(an) * q[0]; y = 20 + m_sin(an) * q[0]; if (y < 48) pd(x, y, 2.2, col, a * (0.2 + 0.8 * m_pow(j / n, 1.3))); } }
    warm(85, 47, 9, 0.22 * S.la * (1 - 0.7 * k.w3[0]), '#ffb050');
  },
  ev: [{ id: 'comet', mean: 900, dur: 18, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.2, 0.75), x = 40 + e.p * 14, y = 38 - e.p * 13, i, j; for (i = 0; i < 24; i++) for (j = -1; j <= 1; j++) pd(x - i * 0.92, y + i * 0.4 + j * i * 0.11, 2.2, '#d8fff0', a * (1 - i / 24) * (j ? 0.4 : 0.8)); pdsp(['.w.', 'www', 'www', '.w.'], { w: '#ffffff' }, x - 1, y - 2, false, a, 2.2); } },
    { id: 'owl', mean: 700, dur: 12, night: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var x = -8 + e.p * 74, y = 34 - m_sin(e.p * 3) * 6, up = m_sin(e.tt * 5) > 0 && e.tt % 4 < 2.2; pdsp(up ? ['aa.......aa', '.aaa...aaa.', '..aaabaaa..', '....aaa....', '.....b.....'] : ['...........', '....aba....', '..aaaaaaa..', '.aaaaaaaaa.', 'aab..b..baa'], { a: q.day ? '#fffdf0' : '#e8fff4', b: '#d09870' }, x, y, false, env(e.p, 0.1, 0.88), 4.5); } }]
});

/* 7 ---------------- Fairground ---------------- */
world({
  id: 'fairground', wc: '#d890bc', wn: '#4c2c70', bk: [12, 22, 33], bolts: [[56, 8], [112, 12]], spl: [[2, 126, 56, 60]], ud: 5.5, name: 'Fairground', how: 'The great wheel turns and carousel horses circle; rain fills the fair with umbrellas, a storm stops the wheel and sets its gondolas swinging',
  mats: { sky: [0, '#fff0f6', '#ffc89c', '#a02c90'], cloud: [0.5, '#ffffff', '#ffdcc4', '#b850a4'], h1: [1, '#ffd0e4', '#ff9c98', '#842480'], h2: [2, '#ffaccc', '#ec6c90', '#681c70'], tn: [2.4, '#ff94bc', '#d85488', '#5c1868'], tn2: [2.4, '#ffe4ee', '#ffb8b0', '#9c3c94'],
    leg: [3, '#d85898', '#9c3078', '#48125c'], rim: [3.4, '#f0609c', '#c03c80', '#e070b8', { g: 0 }], spk: [3.2, '#f890b8', '#d8608c', '#8c3490', { g: 0 }], ca: [3.8, '#ffb83c', '#ffb040', '#ffb038', { g: 0 }], cb: [3.8, '#40bcc8', '#48a8c0', '#3cb4cc', { g: 0 }], cc: [3.8, '#a45cd0', '#8c48b8', '#a060e0', { g: 0 }], cw: [3.8, '#fff8ec', '#fff0c0', '#fff0b0', { e: 1 }], hub: [3.8, '#ffe08c', '#ffe490', '#ffe490', { g: 0 }],
    ta: [4.4, '#e83c74', '#c42c68', '#c42870', { g: 0 }], tb: [4.4, '#fff0e4', '#ffd8b8', '#ffc4a4', { g: 0 }], ins: [4.1, '#ffd8c0', '#ffc088', '#ffb060', { e: 1, off: ['#f8a4c0', '#b85080', '#702068'] }], pol: [4.5, '#ffd060', '#ffd060', '#ffd068', { g: 0, ns: 1, nr: 1 }], hr: [4.3, '#ffffff', '#fff0e0', '#fff0ec', { g: 0, ns: 1, nr: 1 }], hr2: [4.3, '#7c50c4', '#6c3ca4', '#6c38ac', { g: 0, ns: 1, nr: 1 }],
    gr: [5, '#d04488', '#8a2470', '#3c0e50'], gr2: [4, '#ec6ca4', '#b43c80', '#54165f'], fn: [6, '#b83480', '#701c68', '#300a44'] },
  glow: { x: 84, y: 32, r: 76, c: ['#ffffff', '#fff0a8', '#ff98b8'], s: [0.7, 0.8, 0.55] }, sh: [0.6, 1.1, 0.75], rc: '#fff0f8',
  build: function (M) {
    zr(0, 0, W, H, M.sky); zh(function (x) { return 42 - 8 * gs(x, 14, 20) - 6 * gs(x, 60, 16) - 9 * gs(x, 116, 18); }, M.h1); zh(function (x) { return 48 - 3 * m_sin(x * 0.08 + 1) - 2 * m_sin(x * 0.19); }, M.h2);
    /* far striped tents */
    [[104, 24, 36], [122, 18, 41]].forEach(function (t) { var x = t[0], w = t[1], y = t[2], j; for (j = 0; j < 9; j++) { var hw = (w / 2) * m_pow(j / 8, 1.35) + 0.5; for (var i = m_round(x - hw); i <= x + hw; i++) zs(i, y + j, m_floor((i - x) / (hw * 2 + 1) * 6 + 30) % 2 ? M.tn : M.tn2); } zr(x - w / 2 + 1, y + 9, w - 1, 9, M.tn); zr(x - 2, y + 11, 5, 8, M.tn2); zl(x, y - 4, x, y, M.tn); zr(x + 1, y - 4, 4, 2, M.tn2); });
    zh(function () { return 54; }, M.gr2);
    zl(84, 32, 72, 58, M.leg, 3); zl(84, 32, 96, 58, M.leg, 3); zl(77, 48, 91, 48, M.leg, 2); zr(68, 56, 33, 3, M.leg);
    /* carousel */
    zr(15, 38, 36, 18, M.ins); zr(12, 54, 42, 4, M.ta); zr(14, 54, 38, 1, M.pol); zr(31, 38, 4, 17, M.ta);
    for (var j = 0; j < 12; j++) { var hw = 21 * m_pow((j + 1) / 12, 1.25); for (var i = m_round(33 - hw); i <= 33 + hw; i++) zs(i, 25 + j, m_floor((i + 0.5 - 33) / (hw * 2 + 1) * 9 + 36.5) % 2 ? M.ta : M.tb); }
    for (i = 0; i < 7; i++) ze(15 + i * 6, 37.5, 2.4, 2, i % 2 ? M.tb : M.ta); zl(33, 20, 33, 25, M.pol);
    zh(function (x) { return 60 - 2 * gs(x, 84, 40); }, M.gr); for (i = 0; i < 26; i++) { zr(i * 5 + 1, 60, 2, 4, M.fn); } zr(0, 61, W, 1, M.fn);
  },
  init: function (S) { S.a = 0; S.c = 0; },
  dyn: function (k, S, M) {
    clouds(k, S, M.cloud, [[8, 24, 0.9, 0.5], [70, 11, 1, 0.6], [130, 20, 1.1, 0.5], [160, 10, 1, 0.7]]);
    S.go = S.go === undefined ? 1 - S.st : S.go + ((k.storm ? 0 : 1) - S.go) * (1 - m_exp(-k.dt * 0.6)); S.a += k.dt * 0.15 * S.go; S.c += k.dt * 0.4 * S.go; var cx = 84, cy = 32, R = 22, i, a, x, y, cs = [M.ca, M.cb, M.cc];
    for (i = 0; i < 12; i++) { a = S.a + i * TAU / 12; if (i % 2 === 0) zl(cx, cy, cx + m_cos(a) * R, cy + m_sin(a) * R, M.spk); }
    if (!S.ring) { S.ring = []; for (y = -24; y <= 24; y++) for (x = -24; x <= 24; x++) { var d = m_sqrt(x * x + y * y); if ((d <= 22.6 && d > 20.6) || (d <= 13.5 && d > 12.5)) S.ring.push([x, y, d > 20 ? M.rim : M.spk]); } }
    for (i = 0; i < S.ring.length; i++) zs(cx + S.ring[i][0], cy + S.ring[i][1], S.ring[i][2]); ze(cx, cy, 3, 3, M.hub);
    for (i = 0; i < 9; i++) { a = S.a + i * TAU / 9; x = m_round(cx + m_cos(a) * R); y = m_round(cy + m_sin(a) * R); var m = cs[i % 3], gw = m_sin(S.T * 2.1 + i * 0.7) * S.st * 3.4 + k.wf * 2.4 * S.st; if (S.st > 0.05) zl(x, y, x + gw, y + 2, m); x = m_round(x + gw); zr(x - 2, y, 5, 1, m); zr(x - 3, y + 1, 7, 1, m); zr(x - 2, y + 2, 5, 2, M.cw); zr(x - 3, y + 4, 7, 2, m); zr(x - 2, y + 6, 5, 1, m); }
    var hx = [], q; for (i = 0; i < 6; i++) { a = S.c + i * TAU / 6; if (m_sin(a) > -0.25) { x = m_round(33 - m_cos(a) * 15); y = m_round(45 + m_sin(a * 2 + i) * 1.4); if (x < 18 || x > 47) continue; q = i % 2 ? M.hr2 : M.hr; zr(x, 39, 1, 15, M.pol); zsp(['.....h.', '.....hh', '.hhhhh.', 'hhhhhh.', '.hhhhh.', '.h...h.', 'h.....h'], { h: q }, x - 3, y); } }
    strollers(k, S, M, [[8, 5, 59, 2], [30, -4.4, 60, 1], [62, 4.6, 59, 3], [88, -5.4, 60, 2], [112, 4.2, 59, 1], [140, -4.8, 60, 3]]);
    zl(33, 20, 33, 19, M.pol); for (i = 0; i < 6; i++) zr(34 + i, 19 + m_round(m_sin(S.wv - i * 0.8) * (i / 6) * (0.6 + k.wf)), 1, 3, M.ta);
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 40, 21, 30, '#fff0ff'); var i, a, x, y, n = S.la * (1 - 0.65 * k.w3[0]);
    if (S.la > 0.03) { for (i = 0; i < 18; i++) { a = S.a + i * TAU / 18; pd2(84.5 + m_cos(a) * 21.4, 32.5 + m_sin(a) * 21.4, 3.6, i % 2 ? '#fff4b0' : '#ffd0f0', S.la); } warm(84, 32, 26, 0.13 * n, '#ff70b0'); warm(33, 46, 17, 0.22 * n, '#ff9050'); }
    /* string lights over the fence */
    var cs = ['#fff0a0', '#ff9cd0', '#90ecff', '#ffc070']; for (x = 0; x < W; x++) { var u = ((x + 12) % 38) / 38; y = 54 + m_round(9 * u * (1 - u) + m_sin(S.wv * 0.5 + x * 0.08) * k.wf * 1.2); a = x < 54 ? 0.55 : 1; pd2(x, y, 7, '#8c2c6c', 0.7 * a); if (x % 5 === 2) { var cc = cs[((x / 5) | 0) % 4], b = a * (0.75 + 0.25 * S.la); pd2(x, y + 1, 7, cc, b); pd2(x + 1, y + 1, 7, cc, b); pd2(x, y + 2, 7, cc, b); pd2(x + 1, y + 2, 7, cc, b); if (n > 0.1) warm(x, y + 2, 3, 0.16 * n * a, cc); } }
  },
  ev: [{ id: 'balloons', mean: 600, dur: 16, night: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var i, a = env(e.p, 0.08, 0.85), cs = ['#ff5c8c', '#ffc040', '#48c8d8', '#b070e8', '#ff8c60', '#fff0f0']; for (i = 0; i < 6; i++) { var y = 50 - e.p * (52 + hsh(i) * 20) + i * 2, x = 50 + (hsh(i * 3) - 0.5) * 16 * (0.3 + e.p) + e.p * 8 * q.wf * 3 + m_sin(e.tt * 0.8 + i) * 1.5; pdsp(['.aa.', 'aaaa', 'aaaa', '.aa.', '.s..', '.s..'], { a: cs[i], s: '#ffe0f0' }, x, y, false, a, 3.1); } } },
    { id: 'fireworks', mean: 900, dur: 14, night: true, ok: function (q) { return !q.day && !q.rain; }, draw: works([['#fff4c0', '#ffd060', '#ff90b0'], ['#e0ffff', '#80e8f0', '#70b0ff']], [[0.02, 50, 24, 12], [0.3, 70, 13, 11], [0.58, 58, 20, 12]]) }]
});

/* 8 ---------------- Deer Woods ---------------- */
var STAG = ['...............bbbbb...', '.bbbbbbbbbbbbbbbbbbbbt.', 'bbbbbbbbbbbbbbbbbbbbbbt', 'bbbbbbbbbbbbbbbbbbbbbbt', 'bbbbbbbbbbbbbbbbbbbbbb.', 'bbbbbbbbbbbbbbbbbbbbbb.', '.bbbbbbbbbbbbbbbbbbbbb.', '..bbbbbbbbbbbbbbbbbbb..', '...bbbwwwwwwwbbbbbbbb..'];
var ANTL = ['a...a...........a...a', 'aa..aa.........aa..aa', '.aa.aa..a...a..aa.aa.', '.aaaaa..a...a..aaaaa.', '..aaaaaaa...aaaaaaa..', '....aaaaa...aaaaa....', '......aaaa.aaaa......', '........aa.aa........'];
world({
  id: 'deerwoods', wc: '#8cb0a4', wn: '#24505c', bk: [14, 25, 36], bolts: [[70, 8], [40, 10]], spl: [[22, 108, 50, 60]], name: 'Deer Woods', how: 'A stag lifts and dips its antlers in a glowing clearing while light beams drift and leaves fall; rain greys the clearing and drips through, a storm heaves the canopy and tears leaves loose',
  mats: { sky: [0, '#fffff0', '#fff0a0', '#c8e888'], sun: [0.2, '#fffce0', '#fff8c8', '#f8ffd8', { g: 0 }], t1: [1, '#e4f8bc', '#f8d080', '#7cb868'], t2: [2, '#bce890', '#dca868', '#458c54'], g2: [1.8, '#d0f0a0', '#f0c078', '#5c9c58'], t3: [3, '#8cd070', '#c07868', '#2a6a4c'], g3: [3, '#98d878', '#d08c68', '#34764e'], bush: [3.4, '#74c064', '#b06870', '#215a46'],
    deer: [4, '#d86c48', '#a83c48', '#5c2850', { g: 0 }], dw: [4, '#ffe4c0', '#ffc89c', '#c88c80', { g: 0, ns: 1 }], ant: [4, '#b85444', '#8c3044', '#4c2048', { g: 0 }], nose: [4.1, '#6c3048', '#5c2444', '#2c1034', { g: 0, nr: 1 }], g4: [5, '#60b45c', '#985870', '#1a4c40'], t5: [6, '#48a45c', '#80466c', '#154440'], bk: [6, '#60b86c', '#985878', '#22594c'], lf: [6.5, '#3e9858', '#703c68', '#10383a'] },
  glow: { x: 66, y: [22, 34, 28], r: 66, c: ['#ffffff', '#fff8b8', '#ecffb0'], s: [0.75, 0.85, 0.7] }, sh: [1, 0.7, 0.9], rc: '#f8fff0',
  build: function (M) {
    var i, x; zr(0, 0, W, H, M.sky);
    function trunk(x, w, m, y) { for (var j = 0; j < y; j++) { var f = j > y - 6 ? (j - y + 6) * 0.35 : 0; zr(m_round(x - f), j, m_round(w + 2 * f), 1, m); } }
    [36, 45, 55, 82, 91, 100].forEach(function (x, i) { trunk(x, 2 + (i % 2), M.t1, 45); }); zh(function (x) { return 44 - m_sin(x * 0.2); }, M.g2);
    [[29, 4], [48, 3], [95, 4], [106, 4]].forEach(function (t) { trunk(t[0], t[1], M.t2, 49); zl(t[0] + 2, 22, t[0] + 9, 14, M.t2, 2); });
    zh(function (x) { return 50 - 1.5 * m_sin(x * 0.09 + 1); }, M.g3); [[18, 6], [112, 6]].forEach(function (t) { trunk(t[0], t[1], M.t3, 54); }); zl(23, 24, 34, 15, M.t3, 2); zl(112, 28, 102, 18, M.t3, 2);
    [[28, 52, 7, 5], [36, 53, 5, 4], [104, 52, 8, 6], [97, 54, 5, 4]].forEach(function (b) { ze(b[0], b[1], b[2], b[3], M.bush); });
    zh(function (x) { return 59 - 4 * gs(x, 6, 24) - 5 * gs(x, 124, 22) - 0.6 * m_sin(x * 0.4); }, M.g4);
    for (var j = 0; j < H; j++) { var fl = m_pow(m_max(0, (j - 44) / 20), 2) * 6, l = 8 + 1.6 * m_sin(j * 0.13) + fl, q = 11 + 2 * m_sin(j * 0.11 + 2) + fl; zr(0, j, m_round(l), 1, M.t5); zr(128 - m_round(q), j, m_round(q), 1, M.t5); zr(2 + m_round(m_sin(j * 0.13)), j, 2, 1, M.bk); zr(120 - m_round(m_sin(j * 0.11 + 2) * 1.5), j, 2, 1, M.bk); } zl(6, 34, 22, 22, M.t5, 3); zl(120, 36, 108, 25, M.t5, 3);
  },
  init: function (S) { S.hp = 0; S.fl = []; for (var i = 0; i < 16; i++) S.fl.push([rR(18, 112), rR(26, 58), rR(0, 6)]); S.lv = []; for (i = 0; i < 22; i++) S.lv.push({ x: rR(10, 118), y: rR(0, 60), ph: rR(0, 6) }); },
  dyn: function (k, S, M) {
    var w = k.w3, i, x, y, T = S.T; ze(66, 13 * w[0] + 30 * w[1] + 20 * w[2], 8, 8, M.sun);
    /* canopy scallops, breathing with the wind */
    for (i = 0; i < 15; i++) { x = i * 9.2; var sw = m_round(m_sin(S.wv * 0.45 + i * 1.3) * (0.8 + k.wf * 3.4) + k.wf * 3); var ed = gs(x, 0, 30) + gs(x, 128, 28); ze(x + sw * 0.5, 0, 6.5, 7 + (i * 7) % 5 + 12 * ed, M.t3); ze(x + 5 + sw, -2, 6, 5 + (i * 5) % 4 + 13 * ed, M.lf); }
    /* stag: looks at you, dips its head for a while, then looks up again */
    var cyc = (T + 4) % 26, dip = smooth01(cyc, 9, 11.5) * (1 - smooth01(cyc, 18, 20.5)) * (1 - S.wr) + 0.45 * S.wr, side = m_round(m_sin(T * 0.23) * 1.4), hx = 58 + side - m_round(dip * 3), hy = 31 + m_round(dip * 9);
    zsp(STAG, { b: M.deer, t: M.dw, w: M.dw }, 60, 40);
    [[62, 0], [66, 1], [76, 1], [79, 0]].forEach(function (l) { zr(l[0], 48, l[1] ? 2 : 3, 5, M.deer); zr(l[0] + (l[0] > 70 && !l[1] ? 1 : 0), 52, 2, 6, M.deer); });
    zl(hx + 1, hy + 4, 63, 44, M.deer, 6); zl(hx + 1, hy + 6, 62, 46, M.dw, 2);
    zsp(ANTL, { a: M.ant }, hx - 10, hy - 8); var e1 = m_sin(T * 1.1) > 0.86 ? 1 : 0, e2 = m_sin(T * 0.83 + 2) > 0.88 ? 1 : 0;
    zr(hx - 6, hy + 1 - e1, 4, 2, M.deer); zr(hx + 3, hy + 1 - e2, 4, 2, M.deer); zsp(['.ddddd.', '.ddddd.', '.ddddd.', '..ddd..', '..dwd..', '..www..', '..nnn..'], { d: M.deer, w: M.dw, n: M.nose }, hx - 3, hy);
    zs(hx - 2, hy + 2, M.nose); zs(hx + 2, hy + 2, M.nose);
    for (i = 0; i < 44; i++) { x = i * 3; y = 61 - 4 * gs(x, 6, 24) - 5 * gs(x, 124, 22); var h = 2 + (hsh(i * 2.7) * 3 | 0), l = m_round((k.wf * 3 + 0.5) * m_sin(S.wv * 0.5 + i * 0.4) + k.wf * 2); zl(x, y, x + l, y - h, M.g4, 1); }
  },
  post: function (k, S, M) {
    var i, x, y, w = k.w3, a0 = (0.22 * w[0] + 0.24 * w[1] + 0.17 * w[2]) * (1 - S.cl), col = m3(['#fff8b0', '#ffd060', '#c8f088'], w);
    if (a0 > 0.02) for (i = 0; i < 4; i++) { var o = m_sin(S.T * 0.13 + i * 1.9) * 3, a = a0 * (0.65 + 0.35 * m_sin(S.T * 0.3 + i * 2.2)); for (y = 0; y < 60; y++) { var xl = 92 - i * 19 + o - y * 0.62, ww = 5 + y * 0.1 + i % 2 * 2; for (x = 0; x < ww; x++) { var X = m_floor(xl + x); if (X >= 0 && X < W && DD[B[pI(X, y)]] < 3.5) { var bi = (y * W + X) * 3, ba = a * (1 - y / 75); fb[bi] = m_min(255, fb[bi] + col[0] * ba); fb[bi + 1] = m_min(255, fb[bi + 1] + col[1] * ba); fb[bi + 2] = m_min(255, fb[bi + 2] + col[2] * ba); } } } }
    for (i = 0; i < 9 + 13 * S.st; i++) { var q = S.lv[i]; q.y += k.dt * (2.8 + i % 7 * 0.3 + 5 * S.st); q.x += k.dt * k.wf * (16 + 34 * S.st); if (q.y > 62 || q.x > 126) { q.y = 6; q.x = rR(0, 116); } x = q.x + m_sin(S.T * 0.9 + q.ph) * 3; pd2(x, q.y, 6, '#ffb850', 0.85); pd2(x + 1, q.y, 6, '#ff9848', 0.85); }
  },
  ev: [{ id: 'fox', mean: 600, dur: 14, night: true, draw: function (e, q) { var x = 98 - e.p * 82, a = env(e.p, 0.08, 0.92), s = m_sin(e.tt * 7) > 0; pdsp(['.o.o............', 'ooooo........ooo', 'wooooooooooooooo', '..wooooooooo.oww', '...ooooooooo....'].concat(s ? ['..oo.o...oo.o...', '..o...o..o...o..'] : ['...oo.....oo....', '...oo.....oo....']), { o: q.day ? '#ff8a3c' : q.dusk ? '#ff8848' : '#e08850', w: '#fff4e0' }, x, 51, false, a, 3.9); } },
    { id: 'rabbit', mean: 450, dur: 12, night: true, draw: function (e, q) { var u = (e.tt * 1.1) % 1, x = 24 + (m_floor(e.tt * 1.1) + smooth01(u, 0, 0.6)) * 5, y = 53 - m_round(m_sin(smooth01(u, 0, 0.6) * PI) * 3); pdsp(['....r.r', '....r.r', '....rrr', '.rrrrrr', 'wrrrrr.', '.rr.rr.'], { r: q.night ? '#c8d8b0' : '#fff6e4', w: '#ffffff' }, x, y, false, env(e.p, 0.08, 0.9), 3.9); } }]
});

/* 9 ---------------- Castle Hill ---------------- */
function tower(x, w, top, base, rh, m, mt, mr, win) { zr(x, top, w, base - top, m); zr(x - 1, top, w + 2, 3, mt); if (rh) zp([[x + w / 2, top - rh], [x + w + 2, top], [x - 2, top]], mr); else for (var i = 0; i < w + 2; i += 4) zr(x - 1 + i, top - 2, 2, 2, mt); if (win) for (var y = top + 6; y < base - 6; y += 9) zr(x + (w >> 1) - 1, y, 2, 4, win); }
world({
  id: 'castlehill', bk: [12, 22, 33], bolts: [[34, 12], [48, 8]], spl: [[4, 124, 54, 62]], ud: 5.2, name: 'Castle Hill', how: 'A horse-drawn carriage climbs the winding path to the gate while birds wheel round the towers and long banners stream; rain empties the sky and lights the windows, a storm whips the banners and shuts the gate',
  mats: { sky: [0, '#f4f0ff', '#ffd0b4', '#6a58d4'], sun: [0.3, '#fff4c8', '#fff0b0', '#f8f0d4', { g: 0 }], cloud: [0.6, '#ffffff', '#ffe4dc', '#8c7ce4'], cl2: [2.5, '#ffffff', '#ffd4d4', '#7a68d8'], h1: [1, '#dcd4fc', '#fca8a8', '#5844bc'], h2: [2, '#c4b8f4', '#e488a4', '#4a38a8'],
    kb: [3, '#fbeefc', '#ffd0bc', '#9484e4', { g: 0 }], kbt: [3, '#e4d0f4', '#f0a8a8', '#7a68d0', { g: 0 }], kf: [3.6, '#fff8f0', '#ffdcbc', '#a898f0', { g: 0 }], kft: [3.6, '#ecd8f0', '#f8b4a8', '#8c7cdc', { g: 0 }], roof: [3.4, '#e8609c', '#c84888', '#d0509c', { g: 0 }], rf2: [3.7, '#e8609c', '#c84888', '#d0509c', { g: 0 }], win: [3.8, '#fff0b0', '#ffe890', '#ffdc78', { e: 1, off: ['#b09cdc', '#b87098', '#4c3ca0'] }], win2: [3.2, '#fff0b0', '#ffe890', '#ffdc78', { e: 1, off: ['#b09cdc', '#b87098', '#4c3ca0'] }], gate: [3.8, '#a46cc0', '#94508c', '#38287c', { g: 0 }], ban: [3.9, '#ffb03c', '#ffb040', '#ffb848', { g: 0, ns: 1 }], mi: [2.6, '#ffffff', '#ffdcd0', '#7466cc', { g: 0.3 }], hrs: [5.1, '#fffaf4', '#fff0e0', '#e8e0ff', { g: 0 }], car: [5.1, '#e8486c', '#c83c68', '#e05888', { g: 0 }], cwh: [5.15, '#ffc044', '#ffb848', '#ffc458', { g: 0, ns: 1, nr: 1 }], pole: [3.3, '#b078c0', '#a45c90', '#c0b0f0', { g: 0, ns: 1, nr: 1 }],
    h3: [4, '#a494e8', '#b8689c', '#3a2c90'], h4: [5, '#8474d4', '#8c4c94', '#2c2078'], h5: [6, '#6858bc', '#643a84', '#1f165e'], pa: [4, '#f4e4f8', '#ffc8b0', '#8c78d4', { g: 0 }], pb: [5, '#ecd8f4', '#fcb4a8', '#7864c8', { g: 0 }], tr: [4.5, '#7c6ccc', '#8a4c94', '#281c70'] },
  glow: { x: 66, y: [18, 32, 26], r: 78, c: ['#ffffff', '#fff0b0', '#c8b0ff'], s: [0.7, 0.85, 0.55] }, sh: [0.95, 1, 0.65], rc: '#f8f4ff',
  build: function (M) {
    var y, u, cx, w, i; zr(0, 0, W, H, M.sky);
    zp([[-2, 42], [10, 32], [20, 37], [34, 25], [48, 38], [60, 33], [100, 36], [114, 24], [130, 36], [130, 64], [-2, 64]], M.h1); zh(function (x) { return 46 - 8 * gs(x, 12, 18) - 6 * gs(x, 116, 16) - 9 * gs(x, 78, 30); }, M.h2);
    /* back towers, then keep and front wall */
    tower(71, 7, 21, 46, 11, M.kb, M.kbt, M.roof, M.win2); tower(91, 7, 24, 46, 11, M.kb, M.kbt, M.roof, M.win2); tower(79, 11, 17, 46, 11, M.kb, M.kbt, M.roof, M.win2); zr(60, 32, 50, 14, M.kb);
    tower(58, 8, 30, 48, 10, M.kf, M.kft, M.rf2, M.win); tower(103, 8, 30, 48, 10, M.kf, M.kft, M.rf2, M.win); zr(66, 38, 37, 10, M.kf); for (i = 66; i < 103; i += 4) zr(i, 36, 2, 2, M.kf); zr(66, 39, 37, 1, M.kft); zr(79, 34, 11, 14, M.kf); for (i = 79; i < 90; i += 4) zr(i, 32, 3, 2, M.kf); ze(84, 43, 3, 4, M.gate); zr(81, 43, 7, 6, M.gate); zr(71, 42, 2, 3, M.win); zr(96, 42, 2, 3, M.win);
    zh(function (x) { return 58 - 11 * gs(x, 84, 34) - 1 * m_sin(x * 0.12); }, M.h3);
    zh(function (x) { return 61 - 7 * gs(x, 122, 26) - 7 * gs(x, 26, 28); }, M.h4);
    /* path: gate, right bend, left bend, out past the viewer */
    for (y = 47; y < H; y++) { u = (y - 47) / 16; cx = 84 + 13 * m_sin(u * 5.4) * (0.45 + 0.55 * u); w = 3 + u * 7; zr(cx - w / 2, y, m_round(w), 1, y < 56 ? M.pa : M.pb); }
    zh(function (x) { return 66 - 7 * gs(x, 0, 30) - 8 * gs(x, 132, 16); }, M.h5);
  },
  init: function (S) { S.ca = 5; S.bd = 0; S.mi = 0; },
  dyn: function (k, S, M) {
    var w = k.w3, i, x, y; ze(36, 24 * w[0] + 31 * w[1] + 25 * w[2], 7, 7, M.sun);
    clouds(k, S, M.cloud, [[90, 14, 1.2, 1.7], [184, 23, 1.3, 1.3]]);
    S.mi += k.dt * (3.4 + k.wf * 14); for (x = 0; x < W; x++) { var v = x - S.mi, h = (m_sin(v * 0.06) + 0.6 * m_sin(v * 0.13 + 2)) * 3 + 0.8; for (y = m_round(47 - h); y < 49; y++) if (h > 0.5) zs(x, y, M.mi); }
    var ln = m_sin(S.wv * 0.5) * (0.4 + k.wf) + k.wf * 3 * (0.3 + S.st); [[112, 56, 11], [118, 57, 15], [125, 58, 12], [48, 57, 9], [42, 58, 13], [35, 58, 10]].forEach(function (t) { pinez(t[0], t[1], t[2], 3, M.tr, ln); });
    /* long banners */
    [[74, 6, 9], [94, 9, 9], [84, 1, 11], [62, 16, 9], [107, 16, 9]].forEach(function (f, n) { var y = m_max(1, f[1]), L = f[2]; zr(f[0], y, 1, 6, M.pole); for (var i = 0; i < L; i++) { var o = m_round(m_sin(S.wv * 1.35 - i * 0.7 + n) * (0.35 + 1.5 * i / L) * (0.75 + k.wf * 0.8) + (1 - k.wf) * i * 0.16), h = i > L - 3 ? 2 : 4; zr(f[0] + 1 + i, y + o, 1, h, M.ban); } });
    if (S.st > 0.3) for (i = 0; i < 7; i++) zr(81 + i, 41 + (1 - S.st) * -6, 1, 8, i % 2 ? M.kft : M.gate);
    /* carriage: up the path, a rest at the gate, then down again */
    if (S.ca < 25 || S.st < 0.5) S.ca += k.dt * (S.ca < 21 && S.st > 0.3 ? 1.5 : 1); if (S.ca > 48) S.ca = 0; var c = S.ca, up = c < 21, u = up ? 1 - c / 21 : c < 25 ? -1 : (c - 25) / 21; if (u >= 0 && u <= 1.02 && S.st < 0.97) {
      y = 48 + u * 16; var q = (y - 47) / 16, px0 = 84 + 13 * m_sin(q * 5.4) * (0.45 + 0.55 * q), dx = m_cos(q * 5.4) * (up ? -1 : 1), d = dx >= 0 ? 1 : -1, g = m_sin(S.T * 7) > 0, big = y > 53; x = m_round(px0); y = m_round(y);
      if (big) { zsp(['...cccccc..........', '..cccccccc......hh.', '..cwwccwwc.....hhhh', '..cwwccwwc....hhh..', '..cccccccc.hhhhhh..', '...cccccc..hhhhhh..', '..oo....oo.hhhhhh..', '..oo....oo.' + (g ? 'h.h.h.h.' : '.hh..hh.')], { c: M.car, w: M.hrs, o: M.cwh, h: M.hrs }, x - 9, y - 7, d < 0); }
      else zsp(['.cccc.....', '.cwwc...hh', '.cccc.hhhh', '.cccc.hhh.', '.o..o.' + (g ? 'h.h.' : '.hh.')], { c: M.car, w: M.hrs, o: M.cwh, h: M.hrs }, x - 5, y - 4, d < 0); }
    strollers(k, S, M, [[20, 3.6, function (x) { return 63 - 7 * gs(x, 26, 28); }, 1], [116, -3.2, function (x) { return 63 - 7 * gs(x, 122, 26); }, 3]]);
  },
  post: function (k, S, M) {
    pins(k, S, M.sky, 60, 31, 32, '#ffffff');
    /* birds wheeling round the towers, hidden while behind them */
    var ba = 1 - m_max(S.wr, S.sn); S.bd += k.dt * 0.42; if (ba > 0.03) for (var i = 0; i < 6; i++) { var an = S.bd + i * 0.42 + (i % 2) * 0.12, fr = m_sin(an) > 0, x = m_round(82 + m_cos(an) * (34 + i % 3 * 3)), y = m_round(21 + m_sin(an) * 7 + i % 2 * 3 + m_sin(S.T * 0.7 + i) * 1.5); bird(x, y, m_sin(S.T * 6 + i * 1.7) > 0, k.w3[2] > 0.5 ? '#efe6ff' : k.w3[1] > 0.5 ? '#8c3c78' : '#7058b8', ba * (fr ? 1 : 0.8), fr ? 9 : 2.55); }
    var n = S.la * (1 - 0.65 * k.w3[0]); warm(84, 42, 16, 0.15 * n, '#ff9050'); warm(62, 38, 6, 0.18 * n, '#ffa050'); warm(107, 38, 6, 0.18 * n, '#ffa050'); },
  ev: [{ id: 'dragon', mean: 1100, dur: 20, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var an = e.p * 4.2 + 2.6, x = 52 + m_cos(an) * 40, y = 25 + m_sin(an) * 9, fl = -m_sin(an) * 1 > 0 ? false : true, a = env(e.p, 0.1, 0.9), up = m_sin(e.tt * 3.4) > 0, c1 = q.day ? '#38a8a0' : q.dusk ? '#4c78b0' : '#60dcc8', c2 = q.day ? '#70d0b8' : '#a0d8e0'; pdsp(up ? ['.......ww.........', '......wwww........', '.....wwwww....g.g.', 'g....wwwww...ggggg', '.gg..gggggggggggg.', '..gggggggggg......', '.....g...g........'] : ['..............g.g.', 'g............ggggg', '.gg..gggggggggggg.', '..ggwwwwwggg......', '....wwwww.........', '.....www..........', '......w...........'], { g: c1, w: c2 }, x - 9, y - 3, fl, a, 2.9); } },
    { id: 'rider', mean: 700, dur: 22, night: true, draw: function (e, q) { var u = 1 - e.p, y = 48 + u * 13, v = (y - 47) / 16, x = 84 + 13 * m_sin(v * 5.4) * (0.45 + 0.55 * v), s = m_sin(e.tt * 6) > 0, a = env(e.p, 0.1, 0.92); pdsp(['...r...', '..rrr..', '..rr.h.', 'hhhhhhh', 'hhhhh..', s ? 'h.h.h..' : '.h.h...'], { r: '#ffb040', h: q.night ? '#e4d8ff' : '#8c3c80' }, x - 3, y - 5, false, a, 9); } }]
});

/* 10 ---------------- Kangaroo Valley ---------------- */
var ROOS = ['..........e.e..', '..........ebe..', '.........bbbb..', '.........bkbbb.', '.........bbbbn.', '........bbbb...', '.......bbbb....', '.....bbbbbl....', '....bbbbbblbb..', '...bbbbbbbl.b..', '..bbbbbbbbl....', '..bbbbbbbbl....', '..bbbbbbbb.....', '.bbb.bbbb......', '.bb...bbb......', 'bb....bb.......', 'bb.....bb......', '.bbbb..bbbbb...'];
world({
  id: 'kangaroovalley', wc: '#a8b0d0', wn: '#38407c', bk: [11, 19, 27], bolts: [[70, 6], [54, 8]], spl: [[4, 124, 54, 62]], name: 'Kangaroo Valley', how: 'Kangaroos graze in a wide valley of blue gum trees below a farmhouse with a verandah',
  mats: { sky: [0, '#bfe6f8', '#ffb87c', '#3c58a4'], sun: [0.2, '#fff4c0', '#fff0b0', '#eef4ff', { g: 0 }], h1: [1.2, '#94b4e4', '#b088b8', '#4860a4'], h2: [1.8, '#8c8ccc', '#8c6498', '#38488c'], cf: [2.3, '#f0b070', '#f47c48', '#6c6ca4'], h3: [2.8, '#e0bc68', '#b8706c', '#405888'], gr: [3.6, '#a4cc78', '#8c7484', '#34587c'], wat: [3.7, '#78c4e4', '#ffb48c', '#6c98d4', { g: 0.3, ns: 1 }], hs: [3.8, '#fff0d8', '#e8a484', '#6c7cac', { g: 0 }], rf: [3.9, '#88a8c0', '#806c90', '#8098c8', { g: 0 }], win: [3.95, '#ffd878', '#ffe090', '#ffe090', { e: 1, off: ['#6c84a0', '#806078', '#404c78'] }], tr: [4.4, '#f8ecdc', '#f0b494', '#b4c4e4', { g: 0 }], lf: [4.5, '#78a898', '#58687c', '#2c5474', { g: 0.05 }], roo: [4.6, '#b8704c', '#94484c', '#806c8c', { g: 0 }], rl: [4.6, '#ffe0b8', '#f0a888', '#b8b0c8', { g: 0, ns: 1 }], ink: [4.7, '#402438', '#341c38', '#1c1c3c', { g: 0, ns: 1, nr: 1 }], fg: [5, '#64a474', '#5c5070', '#203c60'] },
  glow: { x: 76, y: 14, r: 80, c: ['#fffce8', '#fff0b0', '#d8e8ff'], s: [0.7, 0.8, 0.6] },
  build: function (M) {
    zr(0, 0, W, H, M.sky); ze(76, 14, 5, 5, M.sun);
    zp([[0, 33], [16, 27], [30, 31], [50, 25], [70, 31], [90, 27], [110, 32], [128, 28], [128, 64], [0, 64]], M.h1);
    zp([[0, 36], [22, 33], [44, 37], [66, 34], [88, 38], [108, 34], [128, 36], [128, 64], [0, 64]], M.h2);
    zp([[92, 40], [96, 30], [108, 28], [112, 30], [128, 27], [128, 64], [90, 64]], M.cf);
    zp([[0, 43], [26, 39], [52, 43], [84, 41], [104, 44], [128, 41], [128, 64], [0, 64]], M.h3);
    zp([[0, 51], [30, 48], [64, 50], [98, 48], [128, 50], [128, 64], [0, 64]], M.gr); zp([[62, 51], [66, 51], [72, 54], [92, 58], [84, 62], [60, 60], [66, 55]], M.wat);
    zr(100, 41, 17, 8, M.hs); zp([[97, 41], [102, 35], [115, 35], [120, 41]], M.rf); zr(103, 43, 3, 3, M.win); zr(111, 43, 3, 3, M.win);
    zp([[22, 58], [25, 40], [24, 22], [27, 22], [28, 40], [27, 58]], M.tr); zl(27, 36, 35, 25, M.tr, 2); zl(25, 32, 17, 25, M.tr, 2);
    zp([[8, 26], [13, 19], [18, 20], [23, 14], [31, 15], [33, 18], [41, 19], [44, 25], [36, 28], [33, 25], [27, 26], [22, 23], [17, 28]], M.lf);
    zh(function (x) { return 63 - 5 * smooth01(x, 96, 126) - 3 * smooth01(30 - x, 0, 30); }, M.fg);
  },
  init: function (S) { S.rx = 44; },
  dyn: function (k, S, M) { /* one kangaroo hops across the meadow, rests, and hops on */
    var T = S.T % 22, u = T < 6 ? T / 6 : 1, h = T < 6 ? m_abs(m_sin(u * 6 * PI)) * 5 : 0, x = T < 6 ? 38 + u * 26 : T < 11 ? 64 : T < 17 ? 64 - (T - 11) / 6 * 26 : 38; if (T >= 11 && T < 17) h = m_abs(m_sin((T - 11) * PI)) * 5;
    zsp(ROOS, { b: M.roo, e: M.roo, l: M.rl, k: M.ink, n: M.ink }, x - 7, 41 - h, T >= 11 && T < 17);
  },
  post: function (k, S, M) { warm(105, 45, 7, 0.3 * S.la * (1 - 0.7 * k.w3[0]), '#ffa850'); }, ev: []
});
