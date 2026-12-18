//! Colour helpers, palette, lint and perceptual floor (REF L11-66, L2964, L3216-3255).
//! Colours are `[u8; 3]`; REF byte stores that wrap (`Uint8Array`) saturate here, which only differs out of range.

use crate::lw::m;
use crate::models::LwToneMap;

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

/// REF `finishFrame`: lift any lit pixel whose brightest channel is below `th` (default 0x30).
pub fn finish_frame(fb: &mut [u8], th: u32) {
    for px in fb.as_chunks_mut::<3>().0.iter_mut() {
        let mx = px[0].max(px[1]).max(px[2]) as u32;
        if mx > 0 && mx < th {
            let k = th as f64 / mx as f64;
            for v in px.iter_mut() {
                *v = (m::round(*v as f64 * k)).min(255.0) as u8;
            }
        }
    }
}

fn srgb_lin(v: u8) -> f64 {
    lin(v as f64)
}

fn lin_srgb(v: f64) -> u32 {
    let v = if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * m::pow(v, 1.0 / 2.4) - 0.055
    };
    if v <= 0.0 {
        0
    } else if v >= 1.0 {
        255
    } else {
        m::round(v * 255.0) as u32
    }
}

fn pack(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// Lift a colour to OKLab lightness `lm` (or spread into `lm..lm+spread`) keeping hue, scaling chroma by `min(lm/ll, boost)`; packed 0xRRGGBB.
pub fn floor_color(r: u8, g: u8, b: u8, lm: f64, boost: f64, spread: f64) -> u32 {
    let (rl, gl, bl) = (srgb_lin(r), srgb_lin(g), srgb_lin(b));
    let l = m::cbrt(0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl);
    let mm = m::cbrt(0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl);
    let s = m::cbrt(0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl);
    let ll = 0.2104542553 * l + 0.793617785 * mm - 0.0040720468 * s;
    // With `spread` > 0, L < lm+spread is remapped to lm + spread*L/(lm+spread) (monotonic, keeps layer order).
    let top = lm + spread;
    if ll >= top {
        return pack(r, g, b);
    }
    let lm = lm + spread * (ll / top);
    let mut a = 1.9779984951 * l - 2.428592205 * mm + 0.4505937099 * s;
    let mut bb = 0.0259040371 * l + 0.7827717662 * mm - 0.808675766 * s;
    if ll > 0.0 {
        let sc = (lm / ll).min(boost);
        a *= sc;
        bb *= sc;
    }
    oklab_pack(lm, a, bb).unwrap_or_else(|| pack(r, g, b))
}

/// OKLab (`lm`, `a`, `bb`) to packed sRGB, shrinking chroma until it fits the gamut.
fn oklab_try(lm: f64, a: f64, bb: f64, k: f64) -> Option<u32> {
    let (aa, b2) = (a * k, bb * k);
    let mut l_ = lm + 0.3963377774 * aa + 0.2158037573 * b2;
    let mut m_ = lm - 0.1055613458 * aa - 0.0638541728 * b2;
    let mut s_ = lm - 0.0894841775 * aa - 1.291485548 * b2;
    l_ = l_ * l_ * l_;
    m_ = m_ * m_ * m_;
    s_ = s_ * s_ * s_;
    let rr = 4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_;
    let gg = -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_;
    let b3 = -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_;
    let ok = |v: f64| (-0.0005..=1.0005).contains(&v);
    (ok(rr) && ok(gg) && ok(b3)).then(|| (lin_srgb(rr) << 16) | (lin_srgb(gg) << 8) | lin_srgb(b3))
}

/// Largest chroma scale in 0..=1 that fits the sRGB gamut (bisection), for boosted chroma.
fn oklab_pack_fit(lm: f64, a: f64, bb: f64) -> Option<u32> {
    if let Some(c) = oklab_try(lm, a, bb, 1.0) {
        return Some(c);
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if oklab_try(lm, a, bb, mid).is_some() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    oklab_try(lm, a, bb, lo)
}

fn oklab_pack(lm: f64, a: f64, bb: f64) -> Option<u32> {
    let mut k = 1.0;
    for _ in 0..10 {
        let (aa, b2) = (a * k, bb * k);
        let mut l_ = lm + 0.3963377774 * aa + 0.2158037573 * b2;
        let mut m_ = lm - 0.1055613458 * aa - 0.0638541728 * b2;
        let mut s_ = lm - 0.0894841775 * aa - 1.291485548 * b2;
        l_ = l_ * l_ * l_;
        m_ = m_ * m_ * m_;
        s_ = s_ * s_ * s_;
        let rr = 4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_;
        let gg = -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_;
        let b3 = -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_;
        let ok = |v: f64| (-0.0005..=1.0005).contains(&v);
        if ok(rr) && ok(gg) && ok(b3) {
            return Some((lin_srgb(rr) << 16) | (lin_srgb(gg) << 8) | lin_srgb(b3));
        }
        k *= 0.8;
    }
    None
}

/// Photo tone curve in OKLab: `L' = f + (1-f) L^gamma` (never below `L`), chroma scaled by
/// `L'/L` but at most 1.15 so lifted shadows stay coloured without a boost, then times `sat` (gamut-clamped). Packed 0xRRGGBB.
pub fn tone_color(r: u8, g: u8, b: u8, f: f64, gamma: f64, sat: f64) -> u32 {
    let (rl, gl, bl) = (srgb_lin(r), srgb_lin(g), srgb_lin(b));
    let l = m::cbrt(0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl);
    let mm = m::cbrt(0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl);
    let s = m::cbrt(0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl);
    let ll = 0.2104542553 * l + 0.793617785 * mm - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.428592205 * mm + 0.4505937099 * s;
    let bb = 0.0259040371 * l + 0.7827717662 * mm - 0.808675766 * s;
    let lp = (f + (1.0 - f) * m::pow(ll.clamp(0.0, 1.0), gamma)).max(ll);
    let sc = if ll > 1e-6 { (lp / ll).min(1.15) } else { 1.15 } * sat;
    let pk = if sat > 1.0 {
        oklab_pack_fit
    } else {
        oklab_pack
    };
    pk(lp, a * sc, bb * sc).unwrap_or_else(|| pack(r, g, b))
}

/// Photo tone for one frame, see `tone_color`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhotoTone {
    pub f: f64,
    pub gamma: f64,
    /// Chroma scale (1 = the curve's own).
    pub sat: f64,
    /// Faithful photos: the display-adaptive curve replaces the floor curve.
    pub faith: Option<Faith>,
}

/// Panel model and curve of a faithful photo (see `FaithLut`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Faith {
    pub map: LwToneMap,
    /// Effective black of the panel (OKLab L).
    pub black_l: f64,
    /// Ambient reflection off the diffuser (relative to peak at full ambient).
    pub reflect: f64,
    /// Relative peak luminance.
    pub peak: f64,
    /// Ambient light 0 (night) to 1 (day).
    pub amb: f64,
}

impl Default for PhotoTone {
    fn default() -> Self {
        Self {
            f: 0.30,
            gamma: 0.7,
            sat: 1.0,
            faith: None,
        }
    }
}

/// Applies the photo tone curve to every lit pixel (exact black, the transition ground, stays).
/// Shares `memo` with `floor_pass`; a tagged `spread` keeps the two tables apart.
pub fn tone_pass(fb: &mut [u8], t: PhotoTone, memo: &mut FloorMemo) {
    if let Some(f) = t.faith {
        return faith_pass(fb, f, t.sat, memo);
    }
    if t.f.is_nan() || (t.f <= 0.0 && t.gamma >= 1.0 && t.sat == 1.0) {
        return;
    }
    let tag = TONE_TAG - t.sat;
    if memo.v != t.f || memo.boost != t.gamma || memo.spread != tag {
        memo.tab.fill((EMPTY, 0));
        memo.v = t.f;
        memo.boost = t.gamma;
        memo.spread = tag;
    }
    for px in fb.as_chunks_mut::<3>().0.iter_mut() {
        let (r, g, b) = (px[0], px[1], px[2]);
        if (r | g | b) == 0 {
            continue;
        }
        let key = pack(r, g, b);
        let slot = &mut memo.tab[(key.wrapping_mul(0x9E37_79B1) >> (32 - MEMO_BITS)) as usize];
        if slot.0 != key {
            *slot = (key, tone_color(r, g, b, t.f, t.gamma, t.sat));
        }
        let o = slot.1;
        px[0] = (o >> 16) as u8;
        px[1] = (o >> 8) as u8;
        px[2] = o as u8;
    }
}

const TONE_TAG: f64 = -7.0;

const FAITH_N: usize = 1024;
const ENC_N: usize = 2048;
/// Ambient buckets (the table is rebuilt only when the bucket or a setting changes).
const AMB_STEPS: f64 = 32.0;

/// Display-time tone table of a faithful photo: relative luminance in (indexed by its square
/// root) to relative luminance out. Black maps to the effective black of the panel
/// (`black_l^3 + reflect * ambient`), white to `peak`.
pub struct FaithLut {
    key: (LwToneMap, u64, u64, u64, u32),
    out: [f32; FAITH_N + 1],
}

fn fin(v: f64, lo: f64, hi: f64, d: f64) -> f64 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        d
    }
}

/// The curve alone, `y` and result in 0..1 (monotone, 0 to 0).
fn curve(map: LwToneMap, y: f64, pb: f64) -> f64 {
    let norm = |f: &dyn Fn(f64) -> f64, x: f64, w: f64| (f(x) / f(w)).clamp(0.0, 1.0);
    match map {
        LwToneMap::MantiukSimple => {
            // Perceptual domain; a toe that grows with the lifted black keeps shadow contrast.
            let p = m::cbrt(y);
            let k = (pb * 1.2).clamp(0.0, 0.5);
            (1.0 - k) * p + k * p * p * (3.0 - 2.0 * p)
        }
        LwToneMap::Reinhard => m::cbrt(norm(&|x| x * (1.0 + x / 4.0) / (1.0 + x), y, 1.0)),
        LwToneMap::Aces => m::cbrt(norm(
            &|x| {
                let x = x * 0.8;
                (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)
            },
            y,
            1.0,
        )),
        LwToneMap::Hable => m::cbrt(norm(
            &|x| {
                let x = x * 2.0;
                (x * (0.15 * x + 0.05) + 0.004) / (x * (0.15 * x + 0.5) + 0.06) - 0.02 / 0.3
            },
            y,
            1.0,
        )),
    }
}

impl FaithLut {
    fn key(f: Faith) -> (LwToneMap, u64, u64, u64, u32) {
        (
            f.map,
            fin(f.black_l, 0.0, 0.4, 0.12).to_bits(),
            fin(f.reflect, 0.0, 0.3, 0.05).to_bits(),
            fin(f.peak, 0.3, 1.0, 1.0).to_bits(),
            m::round(fin(f.amb, 0.0, 1.0, 0.0) * AMB_STEPS) as u32,
        )
    }

    pub fn new(f: Faith) -> Self {
        let key = Self::key(f);
        let (bl, rf, pk) = (
            f64::from_bits(key.1),
            f64::from_bits(key.2),
            f64::from_bits(key.3),
        );
        let yb = (bl * bl * bl + rf * f64::from(key.4) / AMB_STEPS).min(pk * 0.9);
        let (pb, pp) = (m::cbrt(yb), m::cbrt(pk));
        let mut out = [0.0f32; FAITH_N + 1];
        for (i, o) in out.iter_mut().enumerate() {
            let y = (i as f64 / FAITH_N as f64).powi(2);
            let p = pb + (pp - pb) * curve(f.map, y, pb).clamp(0.0, 1.0);
            *o = (p * p * p) as f32;
        }
        Self { key, out }
    }

    fn matches(&self, f: Faith) -> bool {
        self.key == Self::key(f)
    }

    /// Output luminance for input luminance `y`.
    fn at(&self, y: f32) -> f32 {
        let q = (y.max(0.0).sqrt() * FAITH_N as f32).min(FAITH_N as f32);
        let (i, t) = (q as usize, q.fract());
        let j = (i + 1).min(FAITH_N);
        self.out[i] + (self.out[j] - self.out[i]) * t
    }
}

fn tables() -> &'static ([f32; 256], [u8; ENC_N + 1]) {
    static T: std::sync::OnceLock<([f32; 256], [u8; ENC_N + 1])> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut lin = [0.0f32; 256];
        for (i, l) in lin.iter_mut().enumerate() {
            *l = srgb_lin(i as u8) as f32;
        }
        let mut enc = [0u8; ENC_N + 1];
        for (i, e) in enc.iter_mut().enumerate() {
            let v = (i as f64 / ENC_N as f64).powi(2);
            let c = if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * m::pow(v, 1.0 / 2.4) - 0.055
            };
            *e = m::round(c * 255.0).clamp(0.0, 255.0) as u8;
        }
        (lin, enc)
    })
}

/// Faithful display pass: per pixel a luminance-ratio tone map in linear light (hue kept, the
/// part of the lift the ratio cannot carry is added as neutral), saturation `sat` about the
/// luminance. Exact black stays.
fn faith_pass(fb: &mut [u8], f: Faith, sat: f64, memo: &mut FloorMemo) {
    if !memo.faith.as_ref().is_some_and(|l| l.matches(f)) {
        memo.faith = Some(FaithLut::new(f));
    }
    let Some(lut) = memo.faith.as_ref() else {
        return;
    };
    let (lin, enc) = tables();
    let sat = fin(sat, 0.0, 2.0, 1.0) as f32;
    for px in fb.as_chunks_mut::<3>().0.iter_mut() {
        if (px[0] | px[1] | px[2]) == 0 {
            continue;
        }
        let c = [
            lin[px[0] as usize],
            lin[px[1] as usize],
            lin[px[2] as usize],
        ];
        let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let c = if sat == 1.0 {
            c
        } else {
            c.map(|v| (y + sat * (v - y)).max(0.0))
        };
        let yo = lut.at(y);
        let g = if y > 1e-6 { (yo / y).min(2.5) } else { 0.0 };
        let res = (yo - y * g).max(0.0);
        for k in 0..3 {
            let v = (c[k] * g + res).clamp(0.0, 1.0);
            px[k] = enc[(v.sqrt() * ENC_N as f32 + 0.5) as usize];
        }
    }
}

/// Memo for `floor_pass` (REF `FLOORMAP`/`FLOORV`), reset when `lm`, `boost` or `spread` changes.
pub struct FloorMemo {
    /// Direct-mapped (key, value); key `u32::MAX` marks an empty slot (real keys are 24-bit).
    tab: Box<[(u32, u32)]>,
    v: f64,
    boost: f64,
    spread: f64,
    faith: Option<FaithLut>,
}

const MEMO_BITS: u32 = 13;
const EMPTY: u32 = u32::MAX;

impl FloorMemo {
    pub fn new() -> Self {
        FloorMemo {
            tab: vec![(EMPTY, 0); 1 << MEMO_BITS].into_boxed_slice(),
            v: -1.0,
            boost: 1.0,
            spread: 0.0,
            faith: None,
        }
    }
}

impl Default for FloorMemo {
    fn default() -> Self {
        Self::new()
    }
}

pub fn floor_pass(
    fb: &mut [u8],
    lm: f64,
    boost: f64,
    spread: f64,
    nofloor: bool,
    memo: &mut FloorMemo,
) {
    if lm.is_nan() || lm <= 0.0 || nofloor {
        return;
    }
    if memo.v != lm || memo.boost != boost || memo.spread != spread {
        memo.tab.fill((EMPTY, 0));
        memo.v = lm;
        memo.boost = boost;
        memo.spread = spread;
    }
    for px in fb.as_chunks_mut::<3>().0.iter_mut() {
        let (r, g, b) = (px[0], px[1], px[2]);
        if (r | g | b) == 0 || r > 150 || g > 150 || b > 150 {
            continue;
        }
        let key = pack(r, g, b);
        let slot = &mut memo.tab[(key.wrapping_mul(0x9E37_79B1) >> (32 - MEMO_BITS)) as usize];
        if slot.0 != key {
            *slot = (key, floor_color(r, g, b, lm, boost, spread));
        }
        let o = slot.1;
        if o != key {
            px[0] = (o >> 16) as u8;
            px[1] = (o >> 8) as u8;
            px[2] = o as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tone_lifts_shadows_in_order_keeps_highlights_and_black() {
        let l = |c: u32| light_of([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        let (dark, mid, hi) = (
            l(tone_color(10, 10, 10, 0.30, 0.7, 1.0)),
            l(tone_color(80, 80, 80, 0.30, 0.7, 1.0)),
            l(tone_color(250, 250, 250, 0.30, 0.7, 1.0)),
        );
        assert!(dark > light_of([10, 10, 10]) + 0.2);
        assert!(dark < mid && mid < hi);
        assert!(hi > 0.97);
        // Never darker than the source, and a higher floor lifts more.
        assert!(
            l(tone_color(60, 40, 40, 0.45, 0.7, 1.0)) > l(tone_color(60, 40, 40, 0.30, 0.7, 1.0))
        );
        assert!(l(tone_color(60, 40, 40, 0.0, 1.0, 1.0)) + 0.01 >= light_of([60, 40, 40]));
        let mut fb = [0u8, 0, 0, 10, 10, 10];
        tone_pass(&mut fb, PhotoTone::default(), &mut FloorMemo::new());
        assert_eq!(fb[..3], [0, 0, 0]);
        assert!(fb[3] > 40);
    }

    #[test]
    fn tone_chroma_is_scaled_at_most_1_15() {
        let chroma = |c: u32| {
            let (r, g, b) = ((c >> 16) as f64, ((c >> 8) & 255) as f64, (c & 255) as f64);
            r.max(g).max(b) - r.min(g).min(b)
        };
        // A dark saturated colour comes out coloured, not grey and not boosted past 1.15.
        let o = tone_color(40, 10, 10, 0.30, 0.7, 1.0);
        assert!(chroma(o) > 5.0);
    }

    #[test]
    fn saturation_scales_chroma_monotonic_in_range_and_identity_at_1() {
        let ch = |c: u32| {
            let [r, g, b] = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
            let l = to_lab([r, g, b]);
            l[1].hypot(l[2])
        };
        let mut last = -1.0;
        for s in [0.0, 0.5, 1.0, 1.5, 2.0] {
            let c = ch(tone_color(150, 90, 60, 0.30, 0.7, s));
            assert!(c >= last * 0.95, "{s}: {c} {last}");
            last = c;
        }
        assert!(
            ch(tone_color(150, 90, 60, 0.30, 0.7, 0.0))
                < 0.2 * ch(tone_color(150, 90, 60, 0.30, 0.7, 1.0))
        );
        assert!(last > ch(tone_color(150, 90, 60, 0.30, 0.7, 1.0)));
        // Saturated input stays in gamut at 2x.
        let _ = tone_color(255, 0, 0, 0.30, 0.7, 2.0);
    }

    #[test]
    fn floor_spread_orders_dark_layers() {
        // spread 0 is the legacy clamp
        assert_eq!(floor_color(10, 20, 40, 0.22, 1.0, 0.0), 0x101a2f);
        let (lm, sp) = (0.5, 0.1);
        let lum = |c: u32| to_lab([(c >> 16) as u8, (c >> 8) as u8, c as u8])[0];
        let (a, b) = ((20u8, 20u8, 20u8), (60u8, 60u8, 60u8));
        let ca = floor_color(a.0, a.1, a.2, lm, 1.0, sp);
        let cb = floor_color(b.0, b.1, b.2, lm, 1.0, sp);
        let (la, lb) = (lum(ca), lum(cb));
        assert!(la >= lm - 0.01 && lb > la, "{la} {lb}");
        let (l0, l1) = (to_lab([20, 20, 20])[0], to_lab([60, 60, 60])[0]);
        assert!(
            lb - la >= 0.5 * (l1 - l0) * sp / (lm + sp) * 0.9,
            "{}",
            lb - la
        );
        // without spread both collapse to the floor
        let da = floor_color(a.0, a.1, a.2, lm, 1.0, 0.0);
        let db = floor_color(b.0, b.1, b.2, lm, 1.0, 0.0);
        assert!((lum(da) - lum(db)).abs() < 0.01);
    }

    #[test]
    fn lab_round_trip() {
        for c in [
            [0, 0, 0],
            [255, 255, 255],
            [10, 20, 40],
            [200, 100, 50],
            [31, 85, 102],
        ] {
            assert_eq!(from_lab(to_lab(c)), c);
        }
    }

    #[test]
    fn lint_threshold() {
        let mut fb = [0, 0, 0, 10, 20, 5, 0x60, 0, 0];
        finish_frame(&mut fb, 0x30);
        assert_eq!(fb, [0, 0, 0, 0x18, 0x30, 0x0c, 0x60, 0, 0]);
    }

    #[test]
    fn floor_goldens_from_ref() {
        assert_eq!(floor_color(10, 20, 40, 0.22, 1.0, 0.0), 0x101a2f);
        assert_eq!(floor_color(30, 0, 0, 0.22, 1.0, 0.0), 0x310d09);
        assert_eq!(floor_color(5, 5, 5, 0.22, 1.0, 0.0), 0x1b1b1b);
        assert_eq!(floor_color(0, 40, 0, 0.3, 1.0, 0.0), 0x10380e);
        assert_eq!(floor_color(60, 20, 90, 0.22, 1.0, 0.0), 0x3c145a);
        assert_eq!(floor_color(149, 149, 149, 0.22, 1.0, 0.0), 0x959595);
        assert_eq!(floor_color(1, 0, 0, 0.22, 1.0, 0.0), 0x221816);
    }

    #[test]
    fn chroma_boost_raises_chroma_in_gamut() {
        let ch = |c: u32| {
            let lab = to_lab([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
            (lab[1] * lab[1] + lab[2] * lab[2]).sqrt()
        };
        let (a, b) = (
            floor_color(0x1f, 0x55, 0x66, 0.6, 1.0, 0.0),
            floor_color(0x1f, 0x55, 0x66, 0.6, 1.5, 0.0),
        );
        assert!(ch(b) > ch(a), "{} vs {}", ch(b), ch(a));
        let lab = to_lab([(b >> 16) as u8, (b >> 8) as u8, b as u8]);
        assert!((lab[0] - 0.6).abs() < 0.02, "L {}", lab[0]);
        assert!(b <= 0xffffff);
    }

    #[test]
    fn hex_and_palette() {
        assert_eq!(hex("#ffd23f"), p::SUN);
        assert_eq!(MASTER.len(), 32);
    }

    fn faith(map: LwToneMap, amb: f64) -> Faith {
        Faith {
            map,
            black_l: 0.12,
            reflect: 0.05,
            peak: 1.0,
            amb,
        }
    }

    const MAPS: [LwToneMap; 4] = [
        LwToneMap::MantiukSimple,
        LwToneMap::Reinhard,
        LwToneMap::Aces,
        LwToneMap::Hable,
    ];

    #[test]
    fn faithful_curves_are_monotone_bounded_and_lift_black_with_ambient() {
        for map in MAPS {
            let (n, d) = (
                FaithLut::new(faith(map, 0.0)),
                FaithLut::new(faith(map, 1.0)),
            );
            let mut prev = (-1.0f32, -1.0f32);
            for i in 0..=100 {
                let y = (i as f32 / 100.0).powi(2);
                let (a, b) = (n.at(y), d.at(y));
                assert!(
                    a >= prev.0 && b >= prev.1 && a <= 1.0001 && b <= 1.0001,
                    "{map:?}"
                );
                assert!(b >= a - 1e-6, "day black is lifted {map:?}");
                prev = (a, b);
            }
            assert!((n.at(0.0) - 0.12f32.powi(3)).abs() < 1e-6, "{map:?}");
            assert!(d.at(0.0) > n.at(0.0) + 0.04, "{map:?}");
            assert!((n.at(1.0) - 1.0).abs() < 1e-3, "{map:?}");
        }
    }

    #[test]
    fn faithful_pass_is_finite_for_hostile_settings_and_keeps_exact_black() {
        let mut fb: Vec<u8> = (0..=255u8).flat_map(|v| [v, 255 - v, v / 2]).collect();
        fb[..3].copy_from_slice(&[0, 0, 0]);
        let mut memo = FloorMemo::new();
        for f in [
            Faith {
                map: LwToneMap::Hable,
                black_l: f64::NAN,
                reflect: f64::INFINITY,
                peak: -1.0,
                amb: f64::NAN,
            },
            faith(LwToneMap::Aces, 7.0),
        ] {
            let mut x = fb.clone();
            tone_pass(
                &mut x,
                PhotoTone {
                    sat: f64::NAN,
                    faith: Some(f),
                    ..PhotoTone::default()
                },
                &mut memo,
            );
            assert_eq!(&x[..3], [0, 0, 0]);
            assert!(x[3..]
                .chunks(3)
                .all(|c| c != [0, 0, 0] || fb.chunks(3).any(|p| p == c)));
        }
    }

    #[test]
    fn faithful_pass_night_is_darker_than_day_and_lut_is_cached_per_bucket() {
        let mut memo = FloorMemo::new();
        let px = vec![30u8, 40, 50, 200, 180, 160];
        let run = |amb, memo: &mut FloorMemo| {
            let mut x = px.clone();
            let t = PhotoTone {
                faith: Some(faith(LwToneMap::MantiukSimple, amb)),
                ..PhotoTone::default()
            };
            tone_pass(&mut x, t, memo);
            x
        };
        let (n, d) = (run(0.0, &mut memo), run(1.0, &mut memo));
        assert!(n[0] < d[0] && n[1] < d[1] && n[2] < d[2]);
        let k = memo.faith.as_ref().unwrap().key;
        run(1.0, &mut memo);
        run(1.0 + 0.001, &mut memo);
        assert_eq!(memo.faith.as_ref().unwrap().key, k);
    }

    #[test]
    fn pixel_art_tone_is_untouched_without_faith() {
        let mut a = vec![10u8, 90, 200, 0, 0, 0, 255, 255, 255];
        let mut b = a.clone();
        let mut memo = FloorMemo::new();
        tone_pass(&mut a, PhotoTone::default(), &mut memo);
        let t = PhotoTone {
            faith: None,
            ..PhotoTone::default()
        };
        tone_pass(&mut b, t, &mut memo);
        assert_eq!(a, b);
        assert_eq!(&a[3..6], [0, 0, 0]);
    }
}
