// mulberry32 u32 stream; must match app/worlds/src/rng.rs Seq exactly.
export class Seq {
  constructor(seed) { this.s = seed >>> 0; this.n = 0; }
  next() {
    this.s = (this.s + 0x6d2b79f5) >>> 0;
    const s = this.s;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = ((t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t) >>> 0;
    this.n++;
    return (t ^ (t >>> 14)) >>> 0;
  }
}
