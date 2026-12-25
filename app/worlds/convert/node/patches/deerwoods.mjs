import { split, same } from './_place.mjs';
export default [
  [/var OFF_L = \[/, m => split + same + m],
  ['q = want[0].length ? want[0][0] : want[0]', 'q = want[5] ? want[5][0] : want[0]'],
  ['q = want[0].length ? want[0][1] > 140 ? a.x : want[0][0] : want[0]', 'q = want[5] ? want[5][1] > 140 ? a.x : want[5][0] : want[0]'],
  ['(want[1] !== a.pl[1] || String(want) !== String(a.pl))', '!samePl(want, a.pl)'], ['String(want) !== String(a.pl)', '!samePl(want, a.pl)'],
  ['L = r.length ? [r[0], r[1]] : [r, r]', 'L = a.pl[5] ? [a.pl[5][0], a.pl[5][1]] : [r, r]'], ['L = r.length ? r : [r, r]', 'L = a.pl[5] ? a.pl[5] : [r, r]'],
  ['if (r.length) r = r[0] + (r[1] - r[0])', 'if (q && q[5]) r = q[5][0] + (q[5][1] - q[5][0])'], ['if (r.length) r = r[1] > 140 ? 88 : r[0] + 0.4 * (r[1] - r[0])', 'if (q && q[5]) r = q[5][1] > 140 ? 88 : q[5][0] + 0.4 * (q[5][1] - q[5][0])'],
  ['if (r.length) {\n      v = act', 'if (a.pl[5]) {\n      v = act'], ["if (r.length) { if (act === 'trot')", "if (a.pl[5]) { if (act === 'trot')"],
];
