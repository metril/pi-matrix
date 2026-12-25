//! pim-world-bench: frame times of the converted Living Window worlds, through the crate's `World` trait. One thread, draws into memory only.
use pi_matrix_worlds::{gfx, rng, world};
use pi_matrix_worlds_kit::rt;
use gfx::canvas::Canvas;
use rng::{Rand, Seq};
use std::time::Instant;
use world::{wnorm, world_frame, Sky, Tod, WorldCtx, WorldIn, WorldState};
const TOD: [(&str, Tod); 3] = [("day", Tod::Day), ("dusk", Tod::Dusk), ("night", Tod::Night)];
const WIND: [f64; 12] = [7., 7., 28., 7., 3., 7., 12., 14., 12., 7., 14., 30.];
const HEAVY: &str = include_str!("heavy.txt");
/// The converted worlds, in registry order.
fn ids() -> Vec<&'static str> { world::WORLD_META.iter().filter(|m| m.style != "classic").map(|m| m.id).collect() }
fn make(id: &str) -> Box<dyn world::World> { world::make_world(id).unwrap() }
struct Inst { st: WorldState, cv: Canvas, ev: Seq, amb: Seq }
impl Inst {
    fn new(id: &str) -> Self { let mut st = WorldState::new("skyline"); st.world = make(id); Inst { st, cv: Canvas::new(), ev: Seq::new(7), amb: Seq::new(1007) } }
    /// Built in the background, as in the app; the wall time that took in ms.
    fn ready(id: &str, h: usize, s: usize) -> (Self, f64) { let mut w = Self::new(id); let t = Instant::now(); w.frame(0.0, h, s, None); while rt::building() { std::thread::sleep(std::time::Duration::from_millis(1)) } (w, t.elapsed().as_secs_f64() * 1e3) }
    /// Processor ms of one frame.
    fn frame(&mut self, t: f64, h: usize, s: usize, force: Option<&str>) -> f64 {
        let c = cpu(); self.cv.clr(); self.cv.no_clip();
        let o = wnorm(&WorldIn { tod: Some(TOD[h].1), wind: Some(WIND[s]), sky: Some(Sky::ALL[s]), ..Default::default() });
        world_frame(&mut self.cv, t, 0.05, &mut self.st, &WorldCtx { force, ..Default::default() }, &o, &mut self.ev, &mut self.amb);
        cpu() - c
    }
    fn sum(&self) -> u32 { self.cv.fb.iter().fold(self.ev.draws() as u32 ^ self.amb.draws() as u32, |h, b| h.wrapping_mul(31).wrapping_add(*b as u32)) }
}
/// Processor time of this thread in ms, so other programs on the device do not count.
fn cpu() -> f64 { #[repr(C)] struct T(i64, i64); extern "C" { fn clock_gettime(c: i32, t: *mut T) -> i32; } let mut t = T(0, 0); unsafe { clock_gettime(3, &mut t) }; t.0 as f64 * 1e3 + t.1 as f64 / 1e6 }
fn q(v: &mut [f64], p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(f64::total_cmp); v[((v.len() as f64 * p) as usize).min(v.len() - 1)] }
/// The three slowest scenes.
fn scan(id: &str) -> String { let (mut w, _) = Inst::ready(id, 0, 0); let mut o = Vec::new(); let mut t = 0.0; for h in 0..3 { for s in 0..12 { let mut a = Vec::new(); for i in 0..90 { t += 0.05; let e = w.frame(t, h, s, None); if i > 65 { a.push(e) } } o.push((q(&mut a, 0.5), h * 12 + s)) } } o.sort_by(|a, b| b.0.total_cmp(&a.0)); format!("{id} {} {} {}", o[0].1, o[1].1, o[2].1) }
fn bench(id: &str, frames: usize, worst_frames: bool) {
    let heavy: Vec<usize> = HEAVY.lines().map(|l| l.split(' ').collect::<Vec<_>>()).find(|l| l[0] == id).map_or(vec![23, 35, 11], |l| l[1..].iter().map(|x| x.parse().unwrap()).collect());
    let (mut first, mut a, mut c, mut worst, mut sum) = (0f64, Vec::new(), Vec::new(), (0.0, String::new()), 0u32);
    for &k in &heavy { let (h, s) = (k / 12, k % 12); let (mut w, bt) = Inst::ready(id, h, s); first = first.max(bt); let mut b = Vec::new(); for i in 1..frames / 6 { b.push(w.frame(i as f64 * 0.05, h, s, None)) } let m = q(&mut b, 0.5); if m > worst.0 { worst = (m, format!("{} {}", Sky::ALL[s].name(), TOD[h].0)) } a.extend(b); sum = sum.wrapping_mul(7).wrapping_add(w.sum()) }
    let evs: Vec<&str> = make(id).events().iter().map(|e| e.id).collect();
    let (mut w, _) = Inst::ready(id, 0, 0); let mut t = 0.0;
    for k in 0..frames / 50 { let s = (k * 5) % 12; for _ in 0..25 { t += 0.05; c.push(w.frame(t, k / 4 % 3, s, if evs.is_empty() { None } else { Some(evs[k / 6 % evs.len()]) })) } }
    sum = sum.wrapping_mul(7).wrapping_add(w.sum());
    if worst_frames { let mut l: Vec<_> = c.iter().enumerate().map(|(i, e)| (*e, i)).collect(); l.sort_by(|a, b| b.0.total_cmp(&a.0)); for (e, i) in l.iter().take(20) { let k = i / 25; println!("  {e:.2} ms, change {k} to {} {}, frame {}", Sky::ALL[(k * 5) % 12].name(), TOD[k / 4 % 3].0, i % 25) } }
    println!("{id:<19}{:>6.2}{:>8.2}{:>8.2}  {:>8.2}{:>8.2}{:>8.2}{:>9.1}  {:<17}{sum:08x}", q(&mut a, 0.5), q(&mut a, 0.99), q(&mut a, 1.0), q(&mut c, 0.5), q(&mut c, 0.99), q(&mut c, 1.0), first, worst.1);
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let arg = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).cloned(); let has = |n: &str| a.iter().any(|x| x == n);
    if has("--help") || has("-h") { println!("pim-world-bench [--world <id>[,<id>...]] [--frames <n per world, default 1800>] [--worst] | --list | --scan | --texts\n--texts counts new texts per 2160 frames, which must go to 0. --worst lists the slowest frames of the changing part. Times are processor ms per frame. Limit in the app: p99 6 ms on a Pi 4. The checksums must be the same on every machine for the same --frames."); return }
    world::ASYNC_INIT.store(true, std::sync::atomic::Ordering::Relaxed); rt::SEED.store(7, std::sync::atomic::Ordering::Relaxed);
    if has("--list") { for i in ids() { println!("{i}") } return }
    let one = arg("--world"); let ids: Vec<&str> = ids().into_iter().filter(|i| one.as_deref().is_none_or(|o| o.split(',').any(|x| x == *i))).collect();
    if ids.is_empty() { eprintln!("unknown world; see --list"); std::process::exit(2) }
    if has("--texts") { let c = || rt::NEW_STRINGS.load(std::sync::atomic::Ordering::Relaxed); for i in ids { let (mut w, _) = Inst::ready(i, 0, 0); let mut v = Vec::new(); for k in 0..216 { if k % 36 == 0 { v.push(c()) } for n in 0..60 { w.frame((k * 60 + n) as f64 * 0.1, k / 4 % 3, k * 5 % 12, None); } } v.push(c()); println!("{i} {}", v.windows(2).map(|x| (x[1] - x[0]).to_string()).collect::<Vec<_>>().join(" ")) } return }
    if has("--scan") { for i in ids { println!("{}", scan(i)) } return }
    println!("build = wall ms until the world is ready, on a second thread"); let st = Instant::now(); let n = arg("--frames").and_then(|s| s.parse().ok()).unwrap_or(1800);
    println!("processor ms per frame    STEADY, 3 heaviest skies   WEATHER CHANGING, with events\n{:<19}{:>6}{:>8}{:>8}  {:>8}{:>8}{:>8}{:>9}  {:<17}checksum", "world", "p50", "p99", "max", "p50", "p99", "max", "build", "slowest sky");
    for i in ids { bench(i, n, has("--worst")) }
    println!("total {:.0} s", st.elapsed().as_secs_f64());
}
