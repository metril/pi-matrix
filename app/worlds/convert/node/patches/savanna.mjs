import { split } from './_place.mjs';
export default [
  ["var LDEF = ['den', 'lie', 1];", split + "var LDEF = [NaN, 'lie', 1, undefined, undefined, null, 'den'];"],
  ["(PL[S.sh].L || LDEF)[0] === 'top'", "(PL[S.sh].L || LDEF)[6] === 'top'"], ["typeof (PL[S.sh].L || LDEF)[0] === 'string'", '!!(PL[S.sh].L || LDEF)[6]'],
  ['x0 = a.pl[0].length ? a.pl[0][0] : a.pl[0]', 'x0 = a.pl[5] ? a.pl[5][0] : a.pl[0]'], ['x1 = x0; if (x0.length) { x1 = x0[1]; x0 = x0[0]; }', 'x1 = x0; if (pl && pl[5]) { x1 = pl[5][1]; x0 = pl[5][0]; }'],
  ["h = pl[0] === 'top' ? 1 : 0", "h = pl[6] === 'top' ? 1 : 0"], ["pl[0] === 'top' || pl[0] === 'den' ? 7 : tx", "pl[6] === 'top' || pl[6] === 'den' ? 7 : tx"],
  ["if (pl[0].length && n !== 'L'", "if (pl[5] && n !== 'L'"], ['!pl[0].length | n', '!pl[5] | n'],
  ["a.lev = x === 'top' ? 1 : 0; a.x = (x === 'top' || x === 'den' ? 7 : x.length ? x[0] + 10 : x) + E7", "a.lev = pl[6] === 'top' ? 1 : 0; a.x = (pl[6] ? 7 : pl[5] ? pl[5][0] + 10 : x) + E7"], ['a.x = (x.length ? (x[0] + x[1]) / 2 : x) + E7', 'a.x = (pl[5] ? (pl[5][0] + pl[5][1]) / 2 : x) + E7'],
  ['d.want[0].length ? d.want[0][0] : d.want[0]', 'd.want[5] ? d.want[5][0] : d.want[0]'], ['a.want[0].length ? a.want[0][0] : a.want[0]', 'a.want[5] ? a.want[5][0] : a.want[0]'],
];
