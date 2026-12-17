//! libm shims so every transcendental is the same on every target (JS `Math.*` ports).

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
pub fn sqrt(x: f64) -> f64 {
    libm::sqrt(x)
}
/// JS `Math.round`: half rounds toward +infinity (Rust `round` rounds away from zero).
pub fn round(x: f64) -> f64 {
    libm::floor(x + 0.5)
}
pub fn floor(x: f64) -> f64 {
    libm::floor(x)
}
pub fn ceil(x: f64) -> f64 {
    libm::ceil(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.49), 0.0);
    }
}
