//! World layer (sky, weather backdrop).

pub mod skyline;

use super::events::{EvQ, EvState};
use super::gfx::canvas::Canvas;
use super::gfx::color::clamp;
use super::m;
use super::rng::Rand;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tod {
    Day,
    Dusk,
    Night,
}

impl Tod {
    /// REF TOD table: (el, bx, by).
    pub fn params(self) -> (f64, f64, f64) {
        match self {
            Tod::Day => (0.72, 62.0, 12.0),
            Tod::Dusk => (0.12, 104.0, 41.0),
            Tod::Night => (-0.45, 60.0, 14.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wx {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Storm,
}

/// Raw world state (REF `wnorm` input); `None` = undefined.
#[derive(Clone, Copy, Default)]
pub struct WorldIn {
    pub tod: Option<Tod>,
    pub wx: Option<Wx>,
    pub wind: Option<f64>,
    pub haze: Option<f64>,
    pub lights: Option<bool>,
    pub future: Option<Wx>,
    pub future_wind: Option<f64>,
}

/// REF `wnorm` result.
#[derive(Clone, Copy, Debug)]
pub struct WorldOpts {
    pub tod: Tod,
    pub wx: Wx,
    pub wind: f64,
    pub haze: f64,
    pub lights: bool,
    pub fx: Option<Wx>,
    pub fwind: Option<f64>,
}

/// REF `wnorm` (unknown or missing wx falls back to clear).
pub fn wnorm(s: &WorldIn) -> WorldOpts {
    let wx = s.wx.unwrap_or(Wx::Clear);
    let tod = s.tod.unwrap_or(Tod::Day);
    WorldOpts {
        tod,
        wx,
        wind: match s.wind {
            None => {
                if wx == Wx::Storm {
                    30.0
                } else {
                    7.0
                }
            }
            Some(w) => clamp(w, 0.0, 40.0),
        },
        haze: match s.haze {
            None => 0.1,
            Some(h) => clamp(h, 0.0, 1.0),
        },
        lights: s.lights.unwrap_or(tod != Tod::Day),
        fx: s.future.filter(|f| *f != wx),
        fwind: s.future_wind.map(|w| clamp(w, 0.0, 40.0)),
    }
}

/// REF `c.s` fields the world layer reads.
#[derive(Clone, Copy, Default)]
pub struct WorldCtx {
    pub night_playlist: bool,
}

#[derive(Default)]
pub struct WorldState {
    pub w: skyline::WState,
    pub ev: Option<EvState>,
}

pub fn hsh(n: f64) -> f64 {
    let n = m::sin(n * 127.1 + 311.7) * 43758.5453;
    n - m::floor(n)
}

pub fn wnoise(x: f64, y: f64) -> f64 {
    let xi = m::floor(x);
    let yi = m::floor(y);
    let mut xf = x - xi;
    let mut yf = y - yi;
    xf = xf * xf * (3.0 - 2.0 * xf);
    yf = yf * yf * (3.0 - 2.0 * yf);
    let a = hsh(xi + yi * 57.0);
    let b = hsh(xi + 1.0 + yi * 57.0);
    let c = hsh(xi + (yi + 1.0) * 57.0);
    let d = hsh(xi + 1.0 + (yi + 1.0) * 57.0);
    a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf
}

pub fn wfbm(x: f64, y: f64) -> f64 {
    wnoise(x, y) * 0.55
        + wnoise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3
        + wnoise(x * 4.3 + 9.1, y * 4.3 + 3.7) * 0.15
}

/// REF `worldFrame` for the skyline world (no +3h future blend; events never fire yet).
/// `ev` = crypto stream (`rU`), `amb` = `Math.random` stream.
#[allow(clippy::too_many_arguments)]
pub fn world_frame(
    cv: &mut Canvas,
    t: f64,
    dt: f64,
    st: &mut WorldState,
    ctx: &WorldCtx,
    o: &WorldOpts,
    ev: &mut dyn Rand,
    amb: &mut dyn Rand,
) {
    if st.ev.is_none() {
        let q = EvQ {
            day: o.tod == Tod::Day,
            dusk: o.tod == Tod::Dusk,
            night: o.tod == Tod::Night,
            storm: o.wx == Wx::Storm,
            clear: o.wx == Wx::Clear,
        };
        st.ev = Some(EvState::new(t, &q, ctx.night_playlist, ev));
    }
    skyline::draw_world(cv, &mut st.w, o, t, dt, amb, None);
    if ctx.night_playlist {
        amber_lut(cv);
    }
}

/// REF `amberLut` (Uint8 stores truncate).
pub fn amber_lut(cv: &mut Canvas) {
    let (px, _) = cv.fb.as_chunks_mut::<3>();
    for p in px {
        let mx = f64::max(f64::max(p[0] as f64, p[1] as f64), p[2] as f64) * 0.8;
        p[0] = mx as u8;
        p[1] = (mx * 0.52) as u8;
        p[2] = (mx * 0.08) as u8;
    }
}
