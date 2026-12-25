// Hand edits before conversion; the comparison runs against the unedited mockup.
export default [
  // a fork is [points..., index, point, index, point]: give every entry one type
  [/var FORK = .*;/, m => m.replace(/\], (\d), \[/g, '], [$1, $1], [')],
  ['streak(F[F[5]], F[6]', 'streak(F[F[5][0]], F[6]'], ['streak(F[F[7]], F[8]', 'streak(F[F[7][0]], F[8]'],
  // corners were an extra property on an array: keep them beside it
  ['function plates(t) {', 'var PLE = []; function plates(t) {'], ['E = p.E, ro', 'E = PLE[n], ro'], ['for (E = p.E = [], i', 'for (E = PLE[n] = [], i'],
];
