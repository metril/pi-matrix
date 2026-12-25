// the shaded colour was remembered under a text key; mixing is as quick
export default [[/id = c\[0\] \* 65536 \+ c\[1\] \* 256 \+ c\[2\] \+ '\|' \+ rn\(A \* 24\), m = mem\[id\]; return m \|\| \(mem\[id\] = (mx\(c, ik, rn\(A \* 24\) \/ 24\))\);/, (m, a) => 'z9 = 0; return ' + a + ';'],
  ['Math.pow(l0, 1.5)', 'l0 * Math.sqrt(l0)'],
  // light on the bottom: sin(a + b) from tables of a, which never changes
  ['function bottom() {', 'var SB9 = null;\nfunction bottom() {\n  if (!SB9) { SB9 = new Float64Array(H * W * 4); for (var y9 = 21; y9 < H; y9++) for (var x9 = 0; x9 < W; x9++) { var a9 = x9 * (0.23 - (y9 - 22) / 41 * 0.1), k9 = (y9 * W + x9) * 4; SB9[k9] = Math.sin(a9); SB9[k9 + 1] = Math.cos(a9); SB9[k9 + 2] = Math.sin(a9 * 0.63); SB9[k9 + 3] = Math.cos(a9 * 0.63); } }\n  var p9, q9, r9, s9, n9;'],
  ['sx = 1.5 * Math.sin(y * 0.33 * (1.3 - d * 0.5) + T);', 'sx = 1.5 * Math.sin(y * 0.33 * (1.3 - d * 0.5) + T); p9 = Math.sin(sx + T * 0.6); q9 = Math.cos(sx + T * 0.6); r9 = Math.sin(y * 0.21 - sx * 0.8 - T); s9 = Math.cos(y * 0.21 - sx * 0.8 - T);'],
  ['v = Math.abs(Math.sin(x * z + sx + T * 0.6) + Math.sin(x * z * 0.63 - sx * 0.8 - T + y * 0.21));', 'n9 = i * 4; v = Math.abs(SB9[n9] * q9 + SB9[n9 + 1] * p9 + SB9[n9 + 2] * s9 + SB9[n9 + 3] * r9);'],
];
