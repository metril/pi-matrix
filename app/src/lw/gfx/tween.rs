//! Easing helpers (REF `ease` L141, `tri` L140, `breath` L2489).

use super::color::clamp;
use crate::lw::m;
use std::f64::consts::TAU;

/// Cubic ease-out on the clamped input.
pub fn ease(t: f64) -> f64 {
    let t = clamp(t, 0.0, 1.0);
    1.0 - m::pow(1.0 - t, 3.0)
}

/// Triangle wave in 0..1 with period 1.
pub fn tri(x: f64) -> f64 {
    let x = x - m::floor(x);
    if x < 0.5 {
        x * 2.0
    } else {
        2.0 - x * 2.0
    }
}

/// Slow 6 s pulse around 1.
pub fn breath(t: f64) -> f64 {
    1.0 + 0.08 * m::sin(t * TAU / 6.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends() {
        assert_eq!(ease(-1.0), 0.0);
        assert_eq!(ease(2.0), 1.0);
        assert_eq!(tri(0.25), 0.5);
        assert_eq!(tri(1.5), 1.0);
        assert!((breath(0.0) - 1.0).abs() < 1e-12);
    }
}
