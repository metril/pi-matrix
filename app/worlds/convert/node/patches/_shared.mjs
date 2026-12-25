// Hand edits to helpers that several worlds copy; applied wherever the text occurs.
export default [
  // 32-bit view on the picture: the same on bytes
  [/function calm\(S\) \{ var A = S\.u4.*?\| 0x02020202; \}/, 'function calm(S) { for (var i = 0; i < W * H * 3; i++) fb[i] = fb[i] & 0xfc | 2; }'],
  [/var A4 = new Uint32Array\(b\.buffer\).*?for \(u = 0; u < A4\.length; u\+\+\) if \(A4\[u\] !== C4\[u\]\) for \(p = .*?; p\+\+\) \{/, 'for (p = 0; p < W * H; p++) {'],
  // the mixed palette was remembered under a long text key; every new text stays in memory for good, and mixing is cheap
  [/id \+= z \+ ',' \+ i \+ ',' \+ a \+ ';';/, ''], [/if \(s\.pk === id\) \{ P = s\.pp; return; \} P = \{\};/, 'P = {};'], [/if \(s\.pk === id\) P = s\.pp; else \{ P = \{\};/, '{ P = {};'], [/ s\.pk = id; s\.pp = P;/, ''],
  // colour mixing in Lab: powers looked up. lin is asked for whole numbers 0..255; dlin gives one, so its steps are searched
  [/function lin\(v\) \{ v \/= 255;(.*)\}\nfunction dlin\(v\) \{(.*)\}\n/, (m, a, b) => `function lin9(v) { v /= 255;${a}}\nfunction dlin9(v) {${b}}\nvar LIN9 = new Float64Array(256), DLI9 = new Float64Array(256);
(function () { for (var i = 0, lo, hi, m; i < 256; i++) { LIN9[i] = lin9(i); if (i > 254) { DLI9[i] = 1e300; continue; } lo = 0; hi = 1.1; for (;;) { m = (lo + hi) / 2; if (m <= lo || m >= hi) break; if (dlin9(m) > i) hi = m; else lo = m; } DLI9[i] = hi; } })();
function lin(v) { return v >= 0 && v <= 255 && v === Math.floor(v) ? LIN9[v] : lin9(v); }
function dlin(v) { var a = 0, i; for (i = 128; i >= 1; i >>= 1) if (v >= DLI9[a + i - 1]) a += i; return a; }\n`],
  // paper worlds: the palette table and the glow map were remembered under text keys; numbers now
  [/gkey = '', pkey = \['', '', '', ''\]/, "gkey = 1e-7, PK9 = new Float64Array(76), PQ9 = new Float64Array(19)"],
  [/var pk = def\.pal \? S\.W\.concat.*?: ''; var pa = !def\.pal \|\| pkS !== S, ph = pa \? 0 : pkH = \(pkH \+ 1\) % 4; if \(pa \|\| pk !== pkey\[ph\]\) for \(pa \? pkey = \[pk, pk, pk, pk\] : pkey\[ph\] = pk, pkS = S, i = ph;/, "var pa = !def.pal || pkS !== S, ph = 0, ck = pa; if (!pa) { pkH = (pkH + 1) % 4; ph = pkH; } if (def.pal) { for (i = 0; i < 12; i++) PQ9[i] = m_round(S.W[i] * 500); for (i = 0; i < 3; i++) PQ9[12 + i] = m_round(w3[i] * 500); PQ9[15] = m_round(S.hz * 500); PQ9[16] = m_round(S.la * 500); PQ9[17] = m_round(S.wr * 500); PQ9[18] = m_round((S.lm || 0) * 500); if (!pa) for (i = 0; i < 19; i++) if (PK9[ph * 19 + i] !== PQ9[i]) ck = true; if (ck) for (i = 0; i < 76; i++) if (pa || Math.floor(i / 19) === ph) PK9[i] = PQ9[i % 19]; }\n    if (ck) for (pkS = S, i = ph;"],
  [/key = m_round\(gx \* 4\) \+ ',' \+ m_round\(gy \* 4\) \+ ',' \+ m_round\(G\.r\);/, 'key = (m_round(gx * 4) * 8192 + m_round(gy * 4)) * 8192 + m_round(G.r);'],
  // no root where the glow is zero anyway
  [/GM\[y \* W \+ x\] = m_max\(0, m_round\(\(1 - m_sqrt\(i \* i \+ j \* j\)\) \* \(LV - 1\)\)\);/, 'GM[y * W + x] = i * i + j * j >= 1 ? 0 : m_round((1 - m_sqrt(i * i + j * j)) * (LV - 1));'],
  // finished lists become typed arrays field by field
  [/\[('\w'(?:, ?'\w')*)\]\.forEach\(function \(n\) \{ R\[n\] = new Float32Array\(R\[n\]\); \}\);/, (m, l) => l.match(/\w/g).map(k => `R.${k} = new Float32Array(R.${k});`).join(' ')],
  // [weight, colours, weight, colours, ...]: two lists
  [/u\.push\(a, PAL\[z\]\[i\]\);/, 'u.push(PAL[z][i]); ua.push(a);'], [/for \(i = 0; i < u\.length; i \+= 2\) \{ a = u\[i\]; e = u\[i \+ 1\]\[j\];/, 'for (i = 0; i < u.length; i++) { a = ua[i]; e = u[i][j];'],
  [/(var u = \[\], |  u = \[\]; )(id = '')(?=.*PAL\[z\]\[i\])/, (m, a, b) => (a[0] === 'v' ? 'var ua = [], u = [], ' : '  var ua = []; u = []; ') + b],
  // a colour remembered its mixed form on itself: mix again, same numbers
  [/function tn\(c\) \{ if \(c\._s !== stp\).*?return c\._v; \}/, 'function tn(c) { return mx(c, toneInk, toneA); }'],
  // one body for the byte picture, one for the float buffer
  [/, d = fb;\n  if \(ton\) \{ d = TB; (.*)\}\n  (if \(a === undefined .*)\n/, (m, a, b) => ';\n  if (ton) { ' + a + b.replace(/\bd\[/g, 'TB[') + ' }\n  else { ' + b.replace(/\bd\[/g, 'fb[') + ' }\n'],
  // tell a painter from a colour where it is used
  [/if \(f\) col\(j, y\)/, "if (typeof col === 'function') col(j, y)"],
  // storm fronts: a way to unpack every shape ahead of time
  [/return \{ make: make, step: step, draw: draw, pick: pick,/, 'return { all: function () { for (var i = 0; i < N8; i++) open(i); }, make: make, step: step, draw: draw, pick: pick,'],
  // twelve cloud decks mixed: one deck after the other along a row, places worked out once a frame
  [/function clouds\(k, S, Q, lf\) \{([\s\S]*?)\n  for \(y = 0; y < (CH|34); y\+\+\) for \(x = 0, j = y \* W \* 3; x < (W|97); x\+\+, j \+= 3\) \{( if \(GT\[y \* W \+ x\] > 3\) continue;)?\n    d = 1e-7; v = 1e-7; a = 1e-7; for \(n = 0; n < act\.length; n\+\+\) \{ i = act\[n\]; m = CM\[i\]; ox = S\.cx\[i\]; .*?a \+= u; \} \}\n([^\n]*)\n/, (m, a, b, c, d, z) => `var DR9 = new Float64Array(W), VR9 = new Float64Array(W), AR9 = new Float64Array(W), PR9 = new Int16Array(W * 12), PS9 = new Int16Array(W * 12), FR9 = new Float64Array(W * 12);
function clouds(k, S, Q, lf) {${a}
  var g, e, u, wi, md, m0, m1, m2, p2;
  for (n = 0; n < act.length; n++) { ox = S.cx[act[n]]; for (x = 0; x < ${c}; x++) { p = Math.floor(x + ox) % CW | 0; if (p < 0) p += CW; PR9[n * W + x] = p; PS9[n * W + x] = p + 1 === CW ? 0 : p + 1; FR9[n * W + x] = x + ox - Math.floor(x + ox); } }
  for (y = 0; y < ${b}; y++) { DR9.fill(1e-7); VR9.fill(1e-7); AR9.fill(1e-7); for (n = 0; n < act.length; n++) { i = act[n]; m = CM[i]; wi = w[i]; md = m.d; m0 = m.v[0]; m1 = m.v[1]; m2 = m.v[2]; for (x = 0; x < ${c}; x++) { g = n * W + x; p = y * CW + PR9[g]; p2 = y * CW + PS9[g]; f = FR9[g]; e = md[p] + (md[p2] - md[p]) * f; DR9[x] += wi * e; if (e > -0.95) { q = f < 0.5 ? p : p2; u = wi * (e + 1); VR9[x] += u * (m0[q] * dv + m1[q] * uv + m2[q] * nv); AR9[x] += u; } } }
  for (x = 0, j = y * W * 3; x < ${c}; x++, j += 3) {${d || ''}
    d = DR9[x]; v = VR9[x]; a = AR9[x];
${z} }
`],
];
