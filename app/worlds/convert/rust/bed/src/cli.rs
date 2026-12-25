//! `<world> check [-v] [--pair] [--warm]` reads JS frames from stdin (node/ref.mjs); `bench`; `trace <seed> <plan file>`.
use crate::{events::{ev_ok, EvQ}, gfx::canvas::Canvas, prof, rng::{Rand, Seq}, rt::{self, Core, Live}, world::{world_frame, wnorm, Factory, Sky, Tod, World, WorldCtx, WorldIn, WorldState}};
use std::io::Read;
const TOD: [(&str, Tod); 3] = [("day", Tod::Day), ("dusk", Tod::Dusk), ("night", Tod::Night)];
pub const WIND: [f64; 12] = [7., 7., 28., 7., 3., 7., 12., 14., 12., 7., 14., 30.];
fn tod(s: &str) -> Tod { TOD.iter().find(|x| x.0 == s).unwrap().1 }
/// The world under test is the only one, and there is no +3 h band to make a twin for.
pub struct Alone;
impl Factory for Alone { fn make(_: &str) -> Option<Box<dyn World>> { None } fn fallback() -> Box<dyn World> { unreachable!() } }
pub struct Inst { st: WorldState<Alone>, cv: Canvas, ev: Seq, amb: Seq }
impl Inst {
    fn new<T: Core>(seed: u32, warm: Option<(f64, f64, Tod, Sky, f64)>) -> Self { let st = WorldState::with(Box::new(warm.map_or_else(Live::<T>::new, |(t, dt, h, s, wind)| Live::<T>::warmed(t, dt, &wnorm(&WorldIn { tod: Some(h), wind: Some(wind), sky: Some(s), ..Default::default() }))))); Inst { st, cv: Canvas::new(), ev: Seq::new(seed), amb: Seq::new(seed + 1000) } }
    fn frame(&mut self, t: f64, dt: f64, tod: Tod, sky: Sky, wind: f64, force: Option<&str>) {
        self.cv.clr(); self.cv.no_clip();
        let o = wnorm(&WorldIn { tod: Some(tod), wind: Some(wind), sky: Some(sky), ..Default::default() });
        world_frame(&mut self.cv, t, dt, &mut self.st, &WorldCtx { force, ..Default::default() }, &o, &mut self.ev, &mut self.amb);
    }
}
struct In<R: Read>(R);
impl<R: Read> In<R> {
    fn u32(&mut self) -> Option<u32> { let mut b = [0; 4]; self.0.read_exact(&mut b).ok()?; Some(u32::from_le_bytes(b)) }
    fn f64(&mut self) -> f64 { let mut b = [0; 8]; self.0.read_exact(&mut b).unwrap(); f64::from_le_bytes(b) }
    fn s(&mut self) -> String { let mut n = [0]; self.0.read_exact(&mut n).unwrap(); let mut b = vec![0; n[0] as usize]; self.0.read_exact(&mut b).unwrap(); String::from_utf8(b).unwrap() }
}
fn check<T: Core>(a: &[String]) {
    let has = |f: &str| a.iter().any(|x| x == f); let (pair, warm) = (has("--pair"), has("--warm"));
    let mut r = In(std::io::BufReader::with_capacity(1 << 20, std::io::stdin().lock())); let mut want = vec![0u8; 24576];
    let (mut frames, mut badf, mut over, mut badpx, mut maxd, mut maxpx, mut desync, mut wf, mut evb, mut evf) = (0, 0, 0, 0u64, 0i32, 0, 0, 0, 0, 0); let mut log = String::new();
    let (mut cases, mut okoff) = (0, 0);
    while let Some(seed) = r.u32() { let n = r.u32().unwrap();
        // the first record: which events each scene allows
        if seed == u32::MAX { let w = Inst::new::<T>(7, None); for _ in 0..n { let (td, sk) = (r.s(), r.s()); let wind = r.f64(); let np = !r.s().is_empty(); let want = r.s();
            let o = w.st.opts(&wnorm(&WorldIn { tod: Some(tod(&td)), wind: Some(wind), sky: Some(Sky::parse(&sk).unwrap()), ..Default::default() })); let q = EvQ::new(&o, 0.0, 0.05, np);
            let got = w.st.world.events().iter().filter(|d| ev_ok(d, &q, np)).map(|d| d.id).collect::<Vec<_>>().join(","); cases += 1; if got != want { okoff += 1; if log.len() < 2500 { log += &format!("    ok {td} {sk} wind {wind} np {np}: [{got}] want [{want}]\n") } } } continue; }
        let mut w: Option<Inst> = None; let mut o = pair.then(|| Inst::new::<T>(seed + 77, None));
        for i in 0..n { let (t, dt, wind, wfl, nev, namb) = (r.f64(), r.f64(), r.f64(), r.f64(), r.f64(), r.f64()); let (td, sk, fc, act) = (r.s(), r.s(), r.s(), r.s()); r.0.read_exact(&mut want).unwrap();
            let (h, k) = (tod(&td), Sky::parse(&sk).unwrap()); let w = w.get_or_insert_with(|| Inst::new::<T>(seed, warm.then_some((t, dt, h, k, wind))));
            if let Some(o) = &mut o { let j = (i as usize / 5 + seed as usize) % 36; o.frame(t * 1.3 + 5.0, dt, TOD[j / 12].1, Sky::ALL[j % 12], WIND[j % 12], None) }
            w.frame(t, dt, h, k, wind, (!fc.is_empty()).then_some(&fc)); frames += 1; let fb = &w.cv.fb; let (mut px, mut fd) = (0, 0);
            for p in 0..8192 { let d = (0..3).map(|c| (fb[p * 3 + c] as i32 - want[p * 3 + c] as i32).abs()).max().unwrap(); if d > 0 { px += 1; fd = fd.max(d) } }
            if (wfl - w.st.floor_cap()).abs() > 1e-9 { wf += 1 }
            let on = w.st.ev.as_ref().and_then(|e| e.active_id()).unwrap_or(""); if !on.is_empty() { evf += 1 } if on != act { evb += 1 }
            let ds = nev as u64 != w.ev.draws() || namb as u64 != w.amb.draws(); if ds { desync += 1 }
            if (px > 0 || ds) && log.len() < 2500 { log += &format!("    seed {seed} frame {i} t {t:.1} {td} {sk} {act}: {px} px, max {fd}, draws {}+{} want {nev}+{namb}\n", w.ev.draws(), w.amb.draws()) }
            if px > 0 { badf += 1; badpx += px; maxd = maxd.max(fd); maxpx = maxpx.max(px); if fd > 2 { over += 1 } } } }
    let ok = frames > 0 && over == 0 && desync == 0 && wf == 0 && evb == 0 && cases > 0 && okoff == 0;
    println!("{} {} frames {frames} differ {badf} over2 {over} max {maxd} worstpx {maxpx} allpx {badpx} evframes {evf} | texts {} | random off {desync}, floor off {wf}, event off {evb}, ok off {okoff}/{cases}", T::ID, if ok { "PASS" } else { "FAIL" }, rt::NEW_STRINGS.load(std::sync::atomic::Ordering::Relaxed));
    if has("-v") { print!("{log}") }
    if !ok { std::process::exit(1) }
}
/// Processor time of this thread in ms: other programs on the machine do not count.
pub fn cpu() -> f64 { #[repr(C)] struct T(i64, i64); extern "C" { fn clock_gettime(c: i32, t: *mut T) -> i32; } let mut t = T(0, 0); unsafe { clock_gettime(3, &mut t) }; t.0 as f64 * 1e3 + t.1 as f64 / 1e6 }
pub fn q(v: &mut [f64], p: f64) -> f64 { v.sort_by(f64::total_cmp); v[((v.len() as f64 * p) as usize).min(v.len() - 1)] }
fn bench<T: Core>() {
    let mut scenes = Vec::new(); let mut first: f64 = 0.0;
    for h in TOD { for (s, wind) in Sky::ALL.into_iter().zip(WIND) { let mut w = Inst::new::<T>(7, None); let mut a = Vec::new(); for i in 0..120 { let c = cpu(); w.frame(i as f64 * 0.05, 0.05, h.1, s, wind, None); let e = cpu() - c; if i == 0 { first = first.max(e) } else if i >= 10 { a.push(e) } } scenes.push((q(&mut a, 0.5), a, format!("{} {}", s.name(), h.0))) } }
    scenes.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut all: Vec<f64> = scenes.iter().flat_map(|s| s.1.clone()).collect(); let mut top: Vec<f64> = scenes[..3].iter().flat_map(|s| s.1.clone()).collect();
    let mut w = Inst::new::<T>(7, None); let mut ch = Vec::new(); let mut t = 0.0; for k in 0..36 { let j = (k * 5) % 12; for _ in 0..80 { let c = cpu(); w.frame(t, 0.05, TOD[k / 4 % 3].1, Sky::ALL[j], WIND[j], None); if k > 0 { ch.push(cpu() - c) } t += 0.05 } }
    println!("{:<15} all p50 {:.3} p99 {:.3} | heaviest p50 {:.3} p99 {:.3} {} | changing p50 {:.3} p99 {:.3} max {:.3} | first {:.1}", T::ID, q(&mut all, 0.5), q(&mut all, 0.99), q(&mut top, 0.5), q(&mut top, 0.99), scenes[0].2, q(&mut ch, 0.5), q(&mut ch, 0.99), q(&mut ch, 1.0), first);
    prof::dump();
}
/// The frames of a plan file (`t dt hour sky wind event`); the last one is traced.
fn trace<T: Core>(a: &[String]) {
    let p = std::fs::read_to_string(&a[2]).unwrap(); let l: Vec<Vec<&str>> = p.lines().map(|x| x.split(' ').collect()).collect(); let mut w = Inst::new::<T>(a[1].parse().unwrap(), None);
    for (i, f) in l.iter().enumerate() { prof::ON.with(|o| o.set(i + 1 == l.len())); let n = |k: usize| f[k].parse::<f64>().unwrap(); w.frame(n(0), n(1), tod(f[2]), Sky::ALL[Sky::ALL.iter().position(|s| s.name() == f[3]).unwrap()], n(4), if f[5].is_empty() { None } else { Some(f[5]) }) }
}
pub fn main<T: Core>() { let a: Vec<String> = std::env::args().skip(1).collect(); match a[0].as_str() { "check" => check::<T>(&a), "bench" => bench::<T>(), "trace" => trace::<T>(&a), _ => panic!("check | bench | trace") } }
