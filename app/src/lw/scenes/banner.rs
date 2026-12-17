//! P1 banner (REF `banner`, sentinel phase 0..6 s). Slides in over 0.25 s.
//! TODO(B): port `banner(yo)` + `GARAGE` sprite, plus WINICON for windows. Two entry points:
//!  - `overlay(cv, t, v)`: draws only the strip on the current canvas (runtime; C composes it
//!    over any base scene). `t` = seconds since `v.t0`.
//!  - `BannerScene`: the REF parity scene (weather day/clear base, `dim_all(0.55)`, then the
//!    overlay). Parity: `sc-sentinel-t3`, `sc-sentinel-t0.1`.
//!
//! Texts must stay seam-safe for 64-character labels (truncate/marquee).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{strip_fill, Canvas, STRIPN};
use crate::lw::gfx::color::{p, scl, Rgb};

pub const NICE: u32 = 8;
/// Banner display time, seconds (design §9).
pub const SHOW_S: f64 = 8.0;
/// Slide in/out time.
pub const SLIDE_S: f64 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BannerKind {
    Garage,
    Window,
    Event,
    Laundry,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BannerView {
    pub kind: BannerKind,
    /// Left text (REF `Garage`).
    pub label: String,
    /// Right text (REF `open 12m`).
    pub detail: String,
    /// Scene time at which the banner started sliding in (REF 0; the scene t is global).
    pub t0: f64,
    /// Total time shown (REF 6; runtime `SHOW_S`).
    pub dur: f64,
}

impl BannerView {
    /// REF sentinel banner.
    pub fn from_ref() -> Self {
        BannerView {
            kind: BannerKind::Garage,
            label: "Garage".into(),
            detail: "open 12m".into(),
            t0: 0.0,
            dur: 6.0,
        }
    }
}

/// TODO(B): REF `banner(yo)` with the slide from `t - v.t0`.
pub fn overlay(cv: &mut Canvas, t: f64, v: &BannerView) {
    let _ = (cv, t, v);
}

/// Strip while a banner shows: 3 LEDs at each end in Warn (REF; design §8 says 6 end LEDs).
pub fn strip_p1() -> Vec<Rgb> {
    strip_fill(|i, _| {
        if !(3..STRIPN - 3).contains(&i) {
            scl(p::WARN, 1.0)
        } else {
            [0, 0, 0]
        }
    })
}

pub struct BannerScene {
    pub view: BannerView,
}

impl BannerScene {
    pub fn new(view: BannerView) -> Self {
        BannerScene { view }
    }
}

impl Scene for BannerScene {
    fn id(&self) -> &'static str {
        "banner"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        // TODO(B): weather day/clear base (`weather::WorldScene` or `draw_world`), `cv.dim_all(0.55)`.
        overlay(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_p1()
    }
}
