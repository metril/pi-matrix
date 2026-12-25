export default [// PK2 is empty only on the first frame ever; counted per run, so that a world built ahead keeps the same clock
  ['if (!PK2.length) return;', 'if (S.n9++ === 0) return;'], ['c.st.jdc3 = { w: {}', 'c.st.jdc3 = { n9: 0, w: {}'],
  ['function weeds() {', 'var WEB = false; function weeds() {'], ['i === 1 !== weeds.b', 'i === 1 !== WEB'], ['weeds.b = true;', 'WEB = true;'], ['weeds.b = false;', 'WEB = false;'],
  // '#fff' read as six digits is 000fff; written out
  [`'#fcc48c', '#fff', '#fff', '#fff', '#3ca8c8', '#a8606c', '#fff', '#fff']`, `'#fcc48c', '#000fff', '#000fff', '#000fff', '#3ca8c8', '#a8606c', '#000fff', '#000fff']`]];