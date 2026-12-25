// PAD rows are plain number lists; what is worked out per row goes in a list of its own
export default [['PAD.forEach(function (p, pi) {', 'var PX_ = []; PAD.forEach(function (p, pi) { var PT_ = { L: null, w: null }; PX_[pi] = PT_;'], ['p.w = [];', 'PT_.w = [];'], ['p.w.push([X, bt])', 'PT_.w.push([X, bt])'], ['p.L = L; p.tops = tops;', 'PT_.L = L;'],
  ['L = p.L; cutOn();', 'L = PX_[i].L; cutOn();'], ['k < p.w.length; k += 2) { m = p.w[k];', 'k < PX_[i].w.length; k += 2) { m = PX_[i].w[k];'],
  ['k < p.w.length; k += 3) { m = p.w[k];', 'k < PX_[i].w.length; k += 3) { m = PX_[i].w[k];']];
