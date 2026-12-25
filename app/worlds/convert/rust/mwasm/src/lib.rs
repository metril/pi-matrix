//! The maths of the crate for node, so that the mockups can be drawn with exactly the same sin and pow as the port.
macro_rules! f { ($($n:ident($($a:ident),+) = $f:ident;)*) => { $(#[no_mangle] pub extern "C" fn $n($($a: f64),+) -> f64 { libm::$f($($a),+) })* } }
f! { m_sin(x) = sin; m_cos(x) = cos; m_tan(x) = tan; m_asin(x) = asin; m_acos(x) = acos; m_atan(x) = atan; m_atan2(y, x) = atan2; m_exp(x) = exp; m_log(x) = log; m_pow(x, y) = pow; m_cbrt(x) = cbrt; m_hypot(x, y) = hypot; }
