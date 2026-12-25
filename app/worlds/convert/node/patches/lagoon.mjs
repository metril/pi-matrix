// one line per field: a chain would give all of them one type
const keys='dd dt gt hr ka lp sp wp cy nx ec swt sn_ pend'.split(' ');
export default [['build(); warmup(c, o);', 'build();'],
  ["var i, q = 'dd dt gt hr ka lp sp wp cy nx ec swt sn_ pend'.split(' '); for (i = 0; i < q.length; i++) this[q[i]] = 0.5; this.sc = this.et = '';", keys.map(k => `this.${k} = 0.5;`).join(' ') + " this.sc = ''; this.et = '';"],
  ['this.wt = this.hw = this.g = this.sws = this.rn = this.rg = this.lf = this.hb = this.fk = null;', 'wt hw g sws rn rg lf hb fk'.split(' ').map(k => `this.${k} = null;`).join(' ')],
  ['this.manta = this.turtle = this.coco = this.rift = this.squall = this.burst = this.slide = this.frond = -1;', 'manta turtle coco rift squall burst slide frond'.split(' ').map(k => `this.${k} = -1;`).join(' ')]];
