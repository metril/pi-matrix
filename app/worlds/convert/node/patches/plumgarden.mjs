// the shaded colour is remembered under a text key: a list of numbers instead, emptied each frame as before
export default [[/id = c\[0\] \* 65536 \+ c\[1\] \* 256 \+ c\[2\] \+ '\|' \+ rn\(A \* 20\), m = mem\[id\]; return m \|\| \(mem\[id\] = (mx\(.*?, A\))\);/, (m, a) => 'id = (c[0] * 65536 + c[1] * 256 + c[2]) * 64 + rn(A * 20), i9, m; for (i9 = 0; i9 < MK9.length; i9++) if (MK9[i9] === id) return MV9[i9]; m = ' + a + '; MK9.push(id); MV9.push(m); return m;'],
  ['LFX, mem = {};', 'LFX, MK9 = [], MV9 = [];'], ['GL.length = 0; mem = {};', 'GL.length = 0; MK9.length = 0; MV9.length = 0;']];
