//! Random sources. REF draws from two streams: `ev` (crypto, `u()`) and `amb` (`Math.random`, `frac()`).

/// u32 source. `u()` = (x+1)/2^32 (REF `rU`), `frac()` = x/2^32 (`Math.random`, mulberry32 `rng()`).
pub trait Rand {
    fn next_u32(&mut self) -> u32;
    /// Number of u32 draws so far (parity check against REF).
    fn draws(&self) -> u64;
    fn u(&mut self) -> f64 {
        (self.next_u32() as f64 + 1.0) / 4294967296.0
    }
    fn frac(&mut self) -> f64 {
        self.next_u32() as f64 / 4294967296.0
    }
}

/// REF `rR(a, b)`.
pub fn r_r(ev: &mut dyn Rand, a: f64, b: f64) -> f64 {
    a + ev.u() * (b - a)
}

/// REF `rI(a, b)`: integer in a..=b (as f64).
pub fn r_i(ev: &mut dyn Rand, a: f64, b: f64) -> f64 {
    a + f64::min(b - a, crate::lw::m::floor(ev.u() * (b - a + 1.0)))
}

/// REF `rP(arr)`: index of a random element.
pub fn r_p(ev: &mut dyn Rand, len: usize) -> usize {
    f64::min(len as f64 - 1.0, crate::lw::m::floor(ev.u() * len as f64)) as usize
}

/// REF `rE()`: exponential variate.
pub fn r_e(ev: &mut dyn Rand) -> f64 {
    -crate::lw::m::ln(ev.u())
}

/// OS entropy, fetched 1024 words at a time.
pub struct OsPool {
    buf: Vec<u32>,
    pos: usize,
    n: u64,
}

impl OsPool {
    pub fn new() -> Self {
        OsPool {
            buf: Vec::new(),
            pos: 0,
            n: 0,
        }
    }
}

impl Default for OsPool {
    fn default() -> Self {
        Self::new()
    }
}

impl Rand for OsPool {
    fn next_u32(&mut self) -> u32 {
        if self.pos >= self.buf.len() {
            let mut bytes = [0u8; 4096];
            getrandom::fill(&mut bytes).expect("os entropy");
            self.buf = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| u32::from_le_bytes(*c))
                .collect();
            self.pos = 0;
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        self.n += 1;
        v
    }
    fn draws(&self) -> u64 {
        self.n
    }
}

/// Deterministic mulberry32 (REF `rng()` without the division).
#[cfg(any(test, feature = "sim"))]
pub struct Seq {
    s: u32,
    n: u64,
}

#[cfg(any(test, feature = "sim"))]
impl Seq {
    pub fn new(seed: u32) -> Self {
        Seq { s: seed, n: 0 }
    }
}

#[cfg(any(test, feature = "sim"))]
impl Rand for Seq {
    fn next_u32(&mut self) -> u32 {
        self.s = self.s.wrapping_add(0x6D2B79F5);
        let s = self.s;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        self.n += 1;
        t ^ (t >> 14)
    }
    fn draws(&self) -> u64 {
        self.n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seq_matches_js() {
        let mut r = Seq::new(1);
        let got: Vec<u32> = (0..8).map(|_| r.next_u32()).collect();
        assert_eq!(
            got,
            [
                2693262067, 11749833, 2265367787, 4213581821, 4159151403, 1207330352, 2632122864,
                3095568220
            ]
        );
        assert_eq!(r.draws(), 8);
    }

    #[test]
    fn os_pool_default() {
        let mut p = OsPool::default();
        let u = p.u();
        assert!(u > 0.0 && u <= 1.0);
        assert!(p.frac() < 1.0);
        assert_eq!(p.draws(), 2);
    }
}
