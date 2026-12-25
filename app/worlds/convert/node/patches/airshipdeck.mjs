export default [[/s\.o\.w = (\{[^}]*\}\[pg\]); s\.o\.w = s\.o\.w \? s\.o\.w\[hr\]/, (m, a) => `var ow = ${a}; s.o.w = ow ? ow[hr]`]];
