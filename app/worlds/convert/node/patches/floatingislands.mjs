export default [['BU = new Int8Array(n);', 'BU = new Int8Array(n); var GP = {};'], ["G['p' + i + '_' + j] = [x, y]", "GP[i + '_' + j] = [x, y]"], ["q = G['p' + i + '_' + j]", "q = GP[i + '_' + j]"],
  // S = put(state0(), {...}): the fields have several types, so set them one by one
  [/S = c\.st\.fi9 = put\(state0\(\), \{([\s\S]*?)\}\); for/, (_, b) => { const out = new Map(); let d = 0, q = ''; const add = () => { const i = q.indexOf(':'); if (i > 0) out.set(q.slice(0, i).trim(), q.slice(i + 1).trim()); q = ''; }; for (const ch of b) { if ('([{'.includes(ch)) d++; if (')]}'.includes(ch)) d--; if (ch === ',' && !d) add(); else q += ch; } add(); return 'S = c.st.fi9 = state0(); ' + [...out].map(([k, v]) => `S.${k} = ${v};`).join(' ') + ' for'; }],
  // FRESH9: what a world built ahead has to forget again
  ['var FNB = [];', 'var FNB = [];\nFRESH9 = function () { FNB.length = 0; };'],
];
