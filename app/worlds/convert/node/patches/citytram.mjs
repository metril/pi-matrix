// colours stay [r,g,b] here instead of being turned into '#rrggbb' text and back
export default [
  ["k = k || 0; p = p || 0; var n = col + k + '.' + p, e;", "k = k || 0; p = p || 0; if (typeof col === 'string') col = C(col); var n = ((col[0] * 65536 + col[1] * 256 + col[2]) * 16 + k) * 64 + p, e;"],
  ['e = C(col); PAL.push({', 'e = col; PAL.push({'],
  ["function sc(col, f) { var e = C(col); return '#' + [0, 1, 2].map(function (i) { return ('0' + Math.round(clamp(e[i] * f, 0, 255)).toString(16)).slice(-2); }).join(''); }", "function sc(col, f) { if (typeof col === 'string') col = C(col); return [Math.round(clamp(col[0] * f, 0, 255)), Math.round(clamp(col[1] * f, 0, 255)), Math.round(clamp(col[2] * f, 0, 255))]; }"],
  ["var e = mix(a, b, f); return '#' + e.map(function (v) { return ('0' + v.toString(16)).slice(-2); }).join('');", 'return mix(a, b, f);'],
  ["T.n === '#d8604c'", 'T.n[0] === 216 && T.n[1] === 96 && T.n[2] === 76'], ["T.n === '#ec7858'", 'T.n[0] === 236 && T.n[1] === 120 && T.n[2] === 88'],
  // the one wall colour of its own in the street plan: a mark instead of a word among numbers
  ["e[3] || '#f4d0b8'", "e[3] ? '#f8dcb4' : '#f4d0b8'"], ["['w', 46, 8, '#f8dcb4']", "['w', 46, 8, 1]"], ["['w', 44, 7, '#f8dcb4']", "['w', 44, 7, 1]"], ["['w', 60, 8, '#f8dcb4']", "['w', 60, 8, 1]"],
];
