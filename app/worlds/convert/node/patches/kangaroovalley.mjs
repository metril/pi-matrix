import { split, same } from './_place.mjs';
export default [
  [/var OFF_L = \[/, m => split + same + m],
  [/function same\(a, b\) \{.*?\n/, 'function same(a, b) { return a === b || samePl(a, b); }\n'],
  ['q = want[0].length ? want[0][0] : want[0]', 'q = want[5] ? want[5][0] : want[0]'],
  ['L = r.length ? r : null', 'L = a.pl[5] || null'],
  ['if (r.length) r = r[0] + 0.4 * (r[1] - r[0])', 'if (q && q[5]) r = q[5][0] + 0.4 * (q[5][1] - q[5][0])'],
];
