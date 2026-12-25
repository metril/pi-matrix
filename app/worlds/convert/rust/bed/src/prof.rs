//! Own time per converted function, only in code generated with PROF=1.
use std::cell::RefCell; use std::collections::HashMap; use std::time::Instant;
struct S { stack: Vec<(&'static str, f64, Instant)>, m: HashMap<&'static str, (f64, u64)> }
thread_local! { static P: RefCell<S> = RefCell::new(S { stack: Vec::new(), m: HashMap::new() }); }
pub struct G;
impl G { pub fn new(n: &'static str) -> G { P.with(|p| { let mut p = p.borrow_mut(); let now = Instant::now(); if let Some(t) = p.stack.last_mut() { t.1 += (now - t.2).as_secs_f64(); } p.stack.push((n, 0.0, now)); }); G } }
impl Drop for G { fn drop(&mut self) { P.with(|p| { let mut p = p.borrow_mut(); let now = Instant::now(); let (n, s, t) = p.stack.pop().unwrap(); let e = p.m.entry(n).or_insert((0.0, 0)); e.0 += s + (now - t).as_secs_f64(); e.1 += 1; if let Some(t) = p.stack.last_mut() { t.2 = now; } }) } }
pub fn dump() { P.with(|p| { let p = p.borrow(); let tot: f64 = p.m.values().map(|x| x.0).sum(); let mut v: Vec<_> = p.m.iter().collect(); v.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0)); for (n, (s, c)) in v.iter().take(22) { println!("  {:5.1}% {:9} calls {:7.0} ns  {}", s / tot * 100.0, c, s / *c as f64 * 1e9, n) } }) }
/// Generated with TRACE=1: one line per call, function id and picture so far, to find the first call that goes wrong.
pub fn trace(id: u32, fb: &[std::cell::Cell<u8>], a: &[(&str, f64)]) { if !ON.with(|o| o.get()) { return } let mut h = 0u32; for b in fb { h = h.wrapping_mul(31).wrapping_add(b.get() as u32) } let s: String = a.iter().filter(|x| x.1.is_finite()).map(|x| format!(" {}={:.14e}", x.0, x.1 + 0.0)).collect(); println!("{id} {h}{s}") }
thread_local! { pub static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
