export default [['k.s = s; state(', 'state('],
  // the bank's edge looked up for whole columns
  [/function brink\(x\) \{(.*)\}\n/, (m, a) => `function brink9(x) {${a}}\nvar BR9 = new Float64Array(160); (function () { for (var i = 0; i < 160; i++) BR9[i] = brink9(i); })();\nfunction brink(x) { return x >= 0 && x < 160 && x === Math.floor(x) ? BR9[x] : brink9(x); }\n`],
  // the hull is at most 2.7 wide: skip the powers outside it
  ['w = w / 7.2; u = hw(w);', 'w = w / 7.2; if (Math.abs(v) > 2.7) continue; u = hw(w);'], ['v = u * sa + v * ca; u = hw(w);', 'v = u * sa + v * ca; if (Math.abs(v) > 2.7) continue; u = hw(w);'],
];
