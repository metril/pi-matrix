// speed: one cloud deck after the other along a row, places worked out once a frame
export default [
  [/  for \(y = 0; y < CH; y\+\+\) \{ q = y \* CW; for \(x = 0, j = y \* W \* 3; x < W; x\+\+, j \+= 3\) \{\n    d = 1e-7; v = 1e-7; a = 1e-7; for \(n = 0; n < na; n\+\+\) \{ i = ACT9\[n\];.*?a \+= u; \} \}\n/, `  var g, md; for (n = 0; n < na; n++) { i = ACT9[n]; for (x = 0; x < W; x++) { ox = x - OA[i] + 1024 * CW; p = Math.floor(ox); PR9[n * W + x] = p & 255; PS9[n * W + x] = (p + 1) & 255; FR9[n * W + x] = ox - p; } }
  for (y = 0; y < CH; y++) { q = y * CW; DR9.fill(1e-7); VR9.fill(1e-7); AR9.fill(1e-7);
    for (n = 0; n < na; n++) { i = ACT9[n]; m = CA[i]; wi = w[i]; md = m.d; V0 = m.v[0]; V1 = m.v[1]; V2 = m.v[2]; for (x = 0; x < W; x++) { g = n * W + x; p = q + PR9[g]; p2 = q + PS9[g]; f = FR9[g]; e = md[p] + (md[p2] - md[p]) * f; DR9[x] += wi * e; if (e > -0.95) { u = wi * (e + 1); VR9[x] += u * ((V0[p] + (V0[p2] - V0[p]) * f) * dv + (V1[p] + (V1[p2] - V1[p]) * f) * uv + (V2[p] + (V2[p2] - V2[p]) * f) * nv); AR9[x] += u; } } }
    for (x = 0, j = y * W * 3; x < W; x++, j += 3) { d = DR9[x]; v = VR9[x]; a = AR9[x];
`],
  ['function clouds(k, S, R) {\n', 'var DR9 = new Float64Array(W), VR9 = new Float64Array(W), AR9 = new Float64Array(W), PR9 = new Int16Array(W * 12), PS9 = new Int16Array(W * 12), FR9 = new Float64Array(W * 12);\nfunction clouds(k, S, R) {\n'],
];
