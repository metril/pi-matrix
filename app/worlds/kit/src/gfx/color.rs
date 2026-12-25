//! Colour helpers and palette (REF L11-66, L2964). The lint, floor and tone passes are in the app.
//! Colours are `[u8; 3]`; REF byte stores that wrap (`Uint8Array`) saturate here, which only differs out of range.

use crate::m;

pub type Rgb = [u8; 3];

/// Parse `#rrggbb` (REF `C`).
pub const fn hex(s: &str) -> Rgb {
    let b = s.as_bytes();
    let mut v = 0u32;
    let mut i = 1;
    while i < 7 {
        let d = match b[i] {
            c @ b'0'..=b'9' => c - b'0',
            c @ b'a'..=b'f' => c - b'a' + 10,
            c @ b'A'..=b'F' => c - b'A' + 10,
            _ => 0,
        };
        v = (v << 4) | d as u32;
        i += 1;
    }
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// Spec palette `P`.
pub mod p {
    use super::{hex, Rgb};
    pub const VOID: Rgb = hex("#000000");
    pub const STRUCTURE: Rgb = hex("#2a3550");
    pub const SKYLINE: Rgb = hex("#1f5566");
    pub const TEXT: Rgb = hex("#fff1dc");
    pub const TEXT2: Rgb = hex("#8fa0c0");
    pub const ACCENT: Rgb = hex("#3b82f6");
    pub const OK: Rgb = hex("#34c27e");
    pub const WARN: Rgb = hex("#e0a23a");
    pub const DANGER: Rgb = hex("#ef5350");
    pub const SUN: Rgb = hex("#ffd23f");
    pub const DUSK1: Rgb = hex("#ff7a3d");
    pub const DUSK2: Rgb = hex("#e0457b");
    pub const DAY1: Rgb = hex("#4aa3ff");
    pub const DAY2: Rgb = hex("#bfe3ff");
    pub const NIGHT1: Rgb = hex("#1c2a78");
    pub const NIGHT2: Rgb = hex("#3a2a7a");
    pub const CLOUD: Rgb = hex("#d6deef");
    pub const SHADE: Rgb = hex("#7484a8");
    pub const RAIN: Rgb = hex("#6fb4ff");
    pub const MOON: Rgb = hex("#f0ead0");
    pub const GLOW: Rgb = hex("#ffc860");
}

pub const MASTER: [Rgb; 32] = [
    hex("#2a3550"),
    hex("#1f5566"),
    hex("#173f4d"),
    hex("#14224a"),
    hex("#1c2a78"),
    hex("#3a2a7a"),
    hex("#26358a"),
    hex("#5a3a8a"),
    hex("#a04a8a"),
    hex("#e0457b"),
    hex("#ff7a3d"),
    hex("#ffb070"),
    hex("#ffd23f"),
    hex("#fff1dc"),
    hex("#d6deef"),
    hex("#8fa0c0"),
    hex("#7484a8"),
    hex("#bfe3ff"),
    hex("#86c4ff"),
    hex("#4aa3ff"),
    hex("#3b82f6"),
    hex("#6fb4ff"),
    hex("#34c27e"),
    hex("#1f7a5a"),
    hex("#2a8a8a"),
    hex("#4a4ab0"),
    hex("#ef5350"),
    hex("#e0a23a"),
    hex("#f0ead0"),
    hex("#3c4a6e"),
    hex("#1a6a5a"),
    hex("#6b7ca0"),
];

pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let f = |i: usize| m::round(a[i] as f64 + (b[i] as f64 - a[i] as f64) * t) as u8;
    [f(0), f(1), f(2)]
}

pub fn scl(c: Rgb, k: f64) -> Rgb {
    let f = |i: usize| clamp(m::round(c[i] as f64 * k), 0.0, 255.0) as u8;
    [f(0), f(1), f(2)]
}

pub fn lin(v: f64) -> f64 {
    let v = v / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        m::pow((v + 0.055) / 1.055, 2.4)
    }
}

fn dlin(v: f64) -> u8 {
    let v = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * m::pow(v, 1.0 / 2.4) - 0.055
    };
    clamp(m::round(v * 255.0), 0.0, 255.0) as u8
}

pub fn to_lab(c: Rgb) -> [f64; 3] {
    let (r, g, b) = (lin(c[0] as f64), lin(c[1] as f64), lin(c[2] as f64));
    let l = m::cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    let mm = m::cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    let s = m::cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    [
        0.2104542553 * l + 0.7936177850 * mm - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * mm + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * mm - 0.8086757660 * s,
    ]
}

pub fn from_lab(lab: [f64; 3]) -> Rgb {
    let mut l = lab[0] + 0.3963377774 * lab[1] + 0.2158037573 * lab[2];
    let mut mm = lab[0] - 0.1055613458 * lab[1] - 0.0638541728 * lab[2];
    let mut s = lab[0] - 0.0894841775 * lab[1] - 1.2914855480 * lab[2];
    l = l * l * l;
    mm = mm * mm * mm;
    s = s * s * s;
    [
        dlin(4.0767416621 * l - 3.3077115913 * mm + 0.2309699292 * s),
        dlin(-1.2684380046 * l + 2.6097574011 * mm - 0.3413193965 * s),
        dlin(-0.0041960863 * l - 0.7034186147 * mm + 1.7076147010 * s),
    ]
}

pub fn mix_lab(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let (x, y) = (to_lab(a), to_lab(b));
    from_lab([
        x[0] + (y[0] - x[0]) * t,
        x[1] + (y[1] - x[1]) * t,
        x[2] + (y[2] - x[2]) * t,
    ])
}

/// Multi-stop OKLab gradient, t in 0..1, optionally quantised to `bands`.
pub fn grad(stops: &[(f64, Rgb)], t: f64, bands: Option<usize>) -> Rgb {
    let mut t = clamp(t, 0.0, 1.0);
    if let Some(n) = bands.filter(|&n| n > 0) {
        t = (((n - 1) as f64).min(m::floor(t * n as f64)) + 0.5) / n as f64;
    }
    for i in 1..stops.len() {
        if t <= stops[i].0 || i == stops.len() - 1 {
            let (a, b) = (stops[i - 1], stops[i]);
            let d = b.0 - a.0;
            return mix_lab(
                a.1,
                b.1,
                clamp((t - a.0) / if d == 0.0 { 1.0 } else { d }, 0.0, 1.0),
            );
        }
    }
    stops[0].1
}

pub fn light_of(c: Rgb) -> f64 {
    to_lab(c)[0]
}
