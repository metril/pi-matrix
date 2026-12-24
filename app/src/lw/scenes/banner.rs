//! P1 banner (REF `banner`, sentinel phase 0..6 s). Slides in over 0.25 s.
//! Two entry points:
//!  - `overlay(cv, t, v)`: draws only the strip on the current canvas (runtime; C composes it
//!    over any base scene). `t` = seconds since `v.t0`.
//!  - `BannerScene`: the REF parity scene (weather day/clear base, `dim_all(0.55)`, then the
//!    overlay). Parity: `sc-sentinel-t3`, `sc-sentinel-t0.1`.
//!
//! Texts stay seam-safe for 64-character labels (truncated to their column).

use super::weather::{Weather, WeatherCtx};
use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{strip_fill, Canvas, STRIPN, W};
use crate::lw::gfx::color::{hex, p, scl, Rgb};
use crate::lw::gfx::font::{measure, text, FontId, TextOpts};
use crate::lw::gfx::tween::ease;
use crate::lw::gfx::wide;
use crate::lw::m;
use crate::lw::world::{Tod, WorldIn, Wx};

const BLACK: Rgb = hex("#000000");
/// REF `GARAGE`.
pub const GARAGE: [&str; 10] = [
    "....##....",
    "..######..",
    ".########.",
    ".#......#.",
    ".########.",
    ".#......#.",
    ".########.",
    ".#......#.",
    ".#......#.",
    ".#......#.",
];
/// REF `WINICON` (also used by the digest).
pub const WINICON: [&str; 9] = [
    "############",
    "#....##....#",
    "#....##....#",
    "#....##....#",
    "############",
    "#....##....#",
    "#....##....#",
    "#....##....#",
    "############",
];
const EVENT: [&str; 9] = [
    "...##...", "...##...", "...##...", "...##...", "...##...", "...##...", "........", "...##...",
    "...##...",
];
const LAUNDRY: [&str; 9] = [
    "..####..", ".#....#.", "#..##..#", "#.#..#.#", "#.#..#.#", "#..##..#", ".#....#.", "..####..",
    "........",
];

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

/// Cuts `s` to at most `w` pixels of `id`.
pub fn fit(id: FontId, s: &str, w: usize) -> String {
    let mut o = s.to_string();
    while !o.is_empty() && measure(id, &o, 1) > w {
        o.pop();
    }
    o
}

/// Slide offset (REF `yo`) at `ph` seconds into a banner shown for `dur`.
fn slide(ph: f64, dur: f64, bh: f64) -> f64 {
    if ph < SLIDE_S {
        -bh + bh * ease(ph / SLIDE_S)
    } else if ph > dur - SLIDE_S {
        -bh * ease((ph - (dur - SLIDE_S)) / SLIDE_S)
    } else {
        0.0
    }
}

/// REF `banner(yo)` with the slide from `t - v.t0`.
pub fn overlay(cv: &mut Canvas, t: f64, v: &BannerView) {
    // A 12 px text line (CJK / emoji) needs a 14 px bar; the ASCII bar stays 12 px.
    let tall = wide::needs_wide(&v.label) || wide::needs_wide(&v.detail);
    let bh = if tall { 14 } else { 12 };
    let yo = m::round(slide(t - v.t0, v.dur, f64::from(bh)));
    cv.rect(0.0, yo, W as i32, bh, p::WARN, 1.0);
    let black = [('#', BLACK)];
    match v.kind {
        BannerKind::Garage => cv.sprite(&GARAGE, &black, 3.0, yo + 1.0, false, 1.0),
        BannerKind::Window => cv.sprite(&WINICON, &black, 3.0, yo + 1.0, false, 1.0),
        BannerKind::Event => cv.sprite(&EVENT, &black, 5.0, yo + 1.0, false, 1.0),
        BannerKind::Laundry => cv.sprite(&LAUNDRY, &black, 4.0, yo + 1.0, false, 1.0),
    }
    // Columns: 18..62 left (clear of the seam), 70..120 right (clear of the corner dot).
    let o = TextOpts::default();
    if tall {
        wide::marquee(cv, &v.label, 18.0, yo + 1.0, 44.0, BLACK, t, &o);
        wide::marquee(cv, &v.detail, 70.0, yo + 1.0, 50.0, BLACK, t, &o);
    } else {
        let l = fit(FontId::Glyph, &v.label, 44);
        text(cv, FontId::Glyph, &l, 18.0, yo + 2.0, BLACK, &o);
        let d = fit(FontId::Glyph, &v.detail, 50);
        text(cv, FontId::Glyph, &d, 70.0, yo + 2.0, BLACK, &o);
    }
    cv.rect((W - 6) as f64, yo + 4.0, 3, 3, BLACK, 1.0);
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
    base: Weather,
}

impl BannerScene {
    pub fn new(view: BannerView) -> Self {
        let base = Weather::new(WeatherCtx {
            world: WorldIn {
                tod: Some(Tod::Day),
                wx: Some(Wx::Clear),
                ..WorldIn::default()
            },
            ..WeatherCtx::default()
        });
        BannerScene { view, base }
    }
}

impl Scene for BannerScene {
    fn id(&self) -> &'static str {
        "banner"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn floor_cap(&self) -> f64 {
        self.base.floor_cap()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.base.draw(cv, c);
        cv.dim_all(0.55);
        overlay(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_p1()
    }
}

#[cfg(test)]
mod i18n_tests {
    use super::*;
    use crate::lw::gfx::font::{seamlog_start, seamlog_take};

    #[test]
    fn wide_banner_is_taller_and_clear_of_the_seam() {
        let mut v = BannerView::from_ref();
        v.t0 = 0.0;
        v.dur = 6.0;
        v.label = "ガレージ 🚗 ドアが開いています".into();
        v.detail = "open 12m".into();
        for t in [0.0, 0.2, 3.0, 5.9] {
            let mut cv = Canvas::new();
            seamlog_start();
            overlay(&mut cv, t, &v);
            assert!(seamlog_take().is_empty(), "t={t}");
        }
        // Mid-banner the bar is 14 px (12 px for ASCII).
        let mut cv = Canvas::new();
        overlay(&mut cv, 3.0, &v);
        let px = |y: usize| cv.fb[(y * 128 + 100) * 3..][..3].to_vec();
        assert_ne!(px(13), [0, 0, 0]);
        assert_eq!(px(14), [0, 0, 0]);
        let mut a = BannerView::from_ref();
        a.t0 = 0.0;
        a.dur = 6.0;
        let mut cv = Canvas::new();
        overlay(&mut cv, 3.0, &a);
        assert_eq!(cv.fb[(12 * 128 + 100) * 3..][..3], [0, 0, 0]);
    }
}
