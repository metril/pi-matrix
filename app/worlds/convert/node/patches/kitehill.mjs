// speed: parts of the fog that depend only on the place, the row or the column are worked out once
export default [
  ['function fognoise(k, S) {', `var FXI = new Int16Array(W * 4), FXF = new Float64Array(W * 2);
function fogcol(n, a, b) { var x, i, f, g; for (x = 0; x < W; x++) { g = x * a + b; i = Math.floor(g); f = g - i; FXF[n * W + x] = f * f * (3 - 2 * f); i = ((i % 64) + 64) % 64 | 0; FXI[n * W + x] = i; FXI[(n + 2) * W + x] = (i + 1) % 64; } }
function fognoise(k, S) {`],
  [/for \(x = 0; x < W; x\+\+\) FNB\[y \* W \+ x\] = pn\(x \* 0\.042 \+ t \* 0\.11, y \* 0\.1 \+ t \* 0\.02, 64\) \* 0\.7 \+ pn\(x \* 0\.11 \+ t \* 0\.17, y \* 0\.24, 64\) \* 0\.3;/, `{ if (!on) { on = 1; fogcol(0, 0.042, t * 0.11); fogcol(1, 0.11, t * 0.17); }
    yy = y * 0.1 + t * 0.02; j = Math.floor(yy); g = yy - j; g = g * g * (3 - 2 * g); b = ((j + 1) & 63) << 6; j = (j & 63) << 6; yy = y * 0.24; j2 = Math.floor(yy); g2 = yy - j2; g2 = g2 * g2 * (3 - 2 * g2); b2 = ((j2 + 1) & 63) << 6; j2 = (j2 & 63) << 6;
    for (x = 0; x < W; x++) { u = NV[j + FXI[x]]; v = NV[b + FXI[x]]; u += (NV[j + FXI[2 * W + x]] - u) * FXF[x]; v += (NV[b + FXI[2 * W + x]] - v) * FXF[x]; u2 = NV[j2 + FXI[W + x]]; v2 = NV[b2 + FXI[W + x]]; u2 += (NV[j2 + FXI[3 * W + x]] - u2) * FXF[W + x]; v2 += (NV[b2 + FXI[3 * W + x]] - v2) * FXF[W + x]; FNB[y * W + x] = (u + (v - u) * g) * 0.7 + (u2 + (v2 - u2) * g2) * 0.3; } }`],
  ['var x, y, t = k.t, z = S.fr < 3 ? 1 : 2;', 'var x, y, t = k.t, z = S.fr < 3 ? 1 : 2, on = 0, yy, j, g, b, j2, g2, b2, u, v, u2, v2;'],
  ['a *= v * smooth01(y + (b - 0.5) * 10, 20, 37);', 'a *= y > 42 ? v : v * smooth01(y + (b - 0.5) * 10, 20, 37);'],
  ['function duskfog(u) { var x, y, j, a;', `var DFA = null, DFB = null;
function duskfog(u) { var x, y, j, a, i; if (!DFA) { DFA = new Float64Array(W * 56); DFB = new Float64Array(W * 56); for (y = 0; y < 56; y++) for (x = 0; x < W; x++) { DFA[y * W + x] = 1 - Math.sqrt((x - 22) * (x - 22) * 0.35 + (y - 33) * (y - 33)) / 34; DFB[y * W + x] = smooth01(x - y * 0.8, 20, 110) * 0.42; } }`],
  ['{ a = 1 - Math.sqrt((x - 22) * (x - 22) * 0.35 + (y - 33) * (y - 33)) / 34; if (a > 0) { a = a * 0.8 * u;', '{ i = y * W + x; a = DFA[i]; if (a > 0) { a = a * 0.8 * u;'],
  ['a = smooth01(x - y * 0.8, 20, 110) * 0.42 * u;', 'a = DFB[i] * u;'],
  [/if \(u > 0\.02\) duskfog\(u\); for \(y = 0; y < 56; y\+\+\) for \(x = 0, i = y \* W, j = i \* 3; x < W; x\+\+, i\+\+, j \+= 3\) \{ b = FNB\[i\]; a = \(y < 9 \? 0\.9 : Math\.max\(0, 0\.9 - \(y - 9\) \* \(0\.024 \+ 0\.008 \* k\.nW\)\)\) - clamp\(\(b - 0\.52\) \* 3\.6, -0\.05, 0\.5\) \* clamp\(\(y \+ 6\) \/ 26, 0\.3, 1\); if \(a <= 0\.02\) continue; a \*= v \* \(1 - 0\.3 \* k\.uW\);/,
    'var ra, rb, rv = v * (1 - 0.3 * k.uW); if (u > 0.02) duskfog(u); for (y = 0; y < 56; y++) { ra = y < 9 ? 0.9 : Math.max(0, 0.9 - (y - 9) * (0.024 + 0.008 * k.nW)); rb = clamp((y + 6) / 26, 0.3, 1); for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) { b = FNB[i]; a = ra - clamp((b - 0.52) * 3.6, -0.05, 0.5) * rb; if (a <= 0.02) continue; a *= rv;'],
  [/(a \*= rv;.*?\* a; \}) \}/, m => m + ' }'],
];
