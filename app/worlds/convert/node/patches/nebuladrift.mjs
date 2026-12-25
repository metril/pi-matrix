export default [['G.sp = [];', ''], ["m['s_' + q] = sp;", '(m.sps || (m.sps = {}))[q] = sp;'], ['var sp = m.s_a, r0', 'var sp = m.sps.a, r0'], [/M === m\.ev \? m\.s_ev.*?m\.s_g2/, m => m.replace(/m\.s_/g, 'm.sps.')],
  ["for (q in m) if (typeof m[q] === 'string') G[k][q] = unpack(m[q], m.w * m.h);", "var L_ = G[k], z_ = m.w * m.h; if (k === 'gas') { L_.o = unpack(MAPS.gas.o, z_); L_.h1 = unpack(MAPS.gas.h1, z_); L_.s = unpack(MAPS.gas.s, z_); L_.f = unpack(MAPS.gas.f, z_); } else { L_.a = unpack(m.a, z_); L_.l0 = unpack(m.l0, z_); if (m.l1) L_.l1 = unpack(m.l1, z_); L_.m = unpack(m.m, z_); if (k === 'hero') { L_.g0 = unpack(MAPS.hero.g0, z_); L_.g1 = unpack(MAPS.hero.g1, z_); L_.g2 = unpack(MAPS.hero.g2, z_); } }"],
  // whole numbers as list places
  ['xi = (xi + yi * w) * 4;', 'ia = ((xi + yi * w) * 4) | 0; ib = ia + w4;'], ['        yi = xi + w4;\n', ''], ['w4 = w * 4, B = S.buf', 'w4 = (w * 4) | 0, ia = 0, ib = 0, B = S.buf'],
  [/o \+= A4\[xi\][\s\S]*?A4\[yi \+ 7\] \* d; \}/, m => m.replace(/A4\[xi/g, 'A4[ia').replace(/A4\[yi/g, 'A4[ib')],
  [/(function dustPass\([^\n]*\n  var )w = m\.w, h = m\.h,(.*?)X0 = MT\.floor\(dx\), Y0 = MT\.floor\(dy\),/, (m, a, b) => a + 'w = m.w | 0, h = m.h | 0,' + b + 'X0 = MT.floor(dx) | 0, Y0 = MT.floor(dy) | 0,'],
  [/(function mapAdd\([^\n]*\n[^\n]*\n  var )w = m\.w, h = m\.h,(.*?)X0 = MT\.floor\(dx\), Y0 = MT\.floor\(dy\),/, (m, a, b) => a + 'w = m.w | 0, h = m.h | 0,' + b + 'X0 = MT.floor(dx) | 0, Y0 = MT.floor(dy) | 0,'],
];
