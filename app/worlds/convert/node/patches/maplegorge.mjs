// the layers are redrawn when the palette changed: a counter instead of a long text key (see _shared)
export default [["pk: '', pp: null, plk", 'pk: 0, pw: new Float64Array(36), pp: null, plk'], ["plk: ['', '', '', '']", 'plk: [-1, -1, -1, -1]'],
  [/(function palette\(h\) \{\n  var ua[^;]*;)/, (m, v) => v + ' for (z = 0; z < 3; z++) for (i = 0; i < 12; i++) { a = h[z] > 0 && w[i] > 0 ? h[z] * w[i] : 0; if (s.pw[z * 12 + i] !== a) { s.pw[z * 12 + i] = a; s.pk++; } }'],
  ["i = s.pk + rn(s.sn * 60) + '/' + rn(s.ice * 60) + '/' + s.fk; if (s.plk[0] === '')", 'i = ((s.pk * 61 + rn(s.sn * 60)) * 61 + rn(s.ice * 60)) * 9 + rn(s.fk * 8); if (s.plk[0] === -1)']];
