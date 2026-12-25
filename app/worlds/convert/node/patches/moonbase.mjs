export default [['S.since > 3 || S.sk.f ?', 'S.since > 3 || S.skf ?'], ['S.sk.f = 1; else S.sk.f = 0;', 'S.skf = 1; else S.skf = 0;'],
  [/for \(j = 0; j < 2; j\+\+\) \{ q = j \? g\.t\[i\] : g\.s\[i\]; (.*)\}\n/, (m, a) => `{ (function () { var q = g.s[i]; ${a}})(); (function () { var q = g.t[i]; ${a}})(); }\n`]];
