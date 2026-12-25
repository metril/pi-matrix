// speed: the northern lights look up their noise instead of a sine for every dot, and skip dots outside the band first
export default [
  ['function aurora(a) {', `var HKY = new Float64Array(512).fill(-1), HVL = new Float64Array(512);
function hshm(n) { var h = n & 511; if (HKY[h] !== n) { HKY[h] = n; HVL[h] = hsh(n); } return HVL[h]; }
function n1m(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hshm(i + s * 131), hshm(i + 1 + s * 131), f); }
function aurora(a) {`],
  [/if \(d < f0\) continue; ray = n1\((.*?), 3\) \* 0\.62 \+ n1\((.*?), 4\) \* 0\.38; f1 = 20 \+ 21 \* n1\((.*?), 5\); k = \(d - f0\) \/ f1; if \(k > 1\) continue;/, (m, p, q, r) => `if (d < f0 || d - f0 > 41.5) continue; f1 = 20 + 21 * n1m(${r}, 5); k = (d - f0) / f1; if (k > 1) continue; ray = n1m(${p}, 3) * 0.62 + n1m(${q}, 4) * 0.38;`],
];
