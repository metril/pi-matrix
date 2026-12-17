//! P0 takeover (REF sentinel phase 6..12 s): pulsing Danger field, `bigIcon`, two text lines,
//! SINCE timer, block-resolve entry. Parity: `sc-sentinel-t8`.

use super::banner::fit;
use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{strip_color, Canvas, H, W};
use crate::lw::gfx::color::{hex, p, scl, Rgb};
use crate::lw::gfx::font::{fmt_time, text, FontId, TextOpts};
use crate::lw::m;
use std::f64::consts::{PI, TAU};

const BLACK: Rgb = hex("#000000");
const WHITE: Rgb = hex("#ffffff");

pub const NICE: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlertKind {
    Alarm,
    Leak,
    Battery,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlertView {
    pub kind: AlertKind,
    /// REF `Alarm` / `Leak` / `On battery`.
    pub line_a: String,
    /// REF `triggered` / `Basement` / `Grid lost`.
    pub line_b: String,
    /// Seconds already elapsed when the takeover starts (runtime: time since the condition began).
    pub since_s: f64,
    /// Scene time at which the takeover started (REF 6: the sentinel phase offset).
    pub t0: f64,
}

impl AlertView {
    /// REF `P0S[n % 3]`.
    pub fn from_ref(n: usize) -> Self {
        let (kind, a, b) = match n % 3 {
            0 => (AlertKind::Alarm, "Alarm", "triggered"),
            1 => (AlertKind::Leak, "Leak", "Basement"),
            _ => (AlertKind::Battery, "On battery", "Grid lost"),
        };
        AlertView {
            kind,
            line_a: a.into(),
            line_b: b.into(),
            since_s: 134.0,
            t0: 6.0,
        }
    }
}

/// REF `bigIcon` (32x32 at `x,y`); `t` drives the animation.
pub fn big_icon(cv: &mut Canvas, kind: AlertKind, x: f64, y: f64, t: f64, col: Rgb) {
    let fr = m::floor(t * 8.0) as i64;
    match kind {
        AlertKind::Alarm => {
            let sw = [0.0, 2.0, 0.0, -2.0][fr.rem_euclid(4) as usize];
            cv.disc(x + 16.0, y + 12.0, 10.0, col, 1.0);
            cv.rect(x + 6.0, y + 13.0, 20, 4, col, 1.0);
            cv.poly_fill(
                &[
                    [x + 6.0, y + 16.0],
                    [x + 26.0, y + 16.0],
                    [x + 30.0, y + 24.0],
                    [x + 2.0, y + 24.0],
                ],
                col,
                1.0,
            );
            cv.hl(x + 1.0, y + 25.0, 30, col, 1.0);
            cv.hl(x + 1.0, y + 26.0, 30, col, 1.0);
            cv.disc(x + 16.0 + sw, y + 30.0, 2.0, col, 1.0);
            cv.rect(x + 14.0, y + 1.0, 4, 3, col, 1.0);
            cv.vl(x + 10.0, y + 8.0, 12, BLACK, 0.35);
            cv.arc(
                x + 16.0,
                y + 14.0,
                15.0,
                PI * 1.05,
                PI * 1.35,
                col,
                0.8,
                1.0,
            );
            cv.arc(
                x + 16.0,
                y + 14.0,
                15.0,
                -PI * 0.35,
                -PI * 0.05,
                col,
                0.8,
                1.0,
            );
        }
        AlertKind::Leak => {
            cv.poly_fill(
                &[
                    [x + 16.0, y + 1.0],
                    [x + 25.0, y + 16.0],
                    [x + 7.0, y + 16.0],
                ],
                col,
                1.0,
            );
            cv.disc(x + 16.0, y + 20.0, 10.0, col, 1.0);
            cv.arc(
                x + 16.0,
                y + 20.0,
                7.0,
                PI * 0.55,
                PI * 0.95,
                BLACK,
                0.45,
                2.0,
            );
            cv.px(x + 11.0, y + 15.0, WHITE, 0.9);
            cv.px(x + 11.0, y + 16.0, WHITE, 0.9);
        }
        AlertKind::Battery => {
            cv.rect(x + 1.0, y + 7.0, 26, 20, col, 1.0);
            cv.rect(x + 3.0, y + 9.0, 22, 16, BLACK, 1.0);
            cv.rect(x + 27.0, y + 13.0, 4, 8, col, 1.0);
            let lvl = 1 + ((fr >> 2) % 2) as i32;
            cv.rect(x + 5.0, y + 11.0, 5 * lvl, 12, col, 0.9);
            cv.poly_fill(
                &[
                    [x + 17.0, y + 9.0],
                    [x + 10.0, y + 18.0],
                    [x + 15.0, y + 18.0],
                    [x + 13.0, y + 25.0],
                    [x + 22.0, y + 15.0],
                    [x + 17.0, y + 15.0],
                ],
                BLACK,
                1.0,
            );
            cv.px(x + 18.0, y + 10.0, col, 1.0);
        }
    }
}

/// REF sentinel P0 branch; `p = t - v.t0`, block resolve over the first 0.9 s.
pub fn render(cv: &mut Canvas, t: f64, v: &AlertView) {
    let ph = t - v.t0;
    let pu = 0.8 + 0.2 * (0.5 + 0.5 * m::sin(ph * TAU - PI / 2.0));
    cv.rect(0.0, 0.0, W as i32, H as i32, scl(p::DANGER, pu), 1.0);
    big_icon(cv, v.kind, 16.0, 16.0, ph, p::TEXT);
    // Text column 66..126: clear of the seam, so titles are cut to 60 px.
    let o = TextOpts::default();
    let a = fit(FontId::Glyph, &v.line_a, 60);
    let b = fit(FontId::Glyph, &v.line_b, 60);
    text(cv, FontId::Glyph, &a, 66.0, 10.0, p::TEXT, &o);
    text(cv, FontId::Glyph, &b, 66.0, 21.0, p::TEXT, &o);
    text(cv, FontId::Mote, "SINCE", 66.0, 34.0, p::TEXT, &o);
    let el = (v.since_s + ph).min(999.0 * 60.0 + 59.0);
    let so = TextOpts {
        outline: Some(BLACK),
        ..TextOpts::default()
    };
    text(cv, FontId::Slab, &fmt_time(el), 66.0, 41.0, p::TEXT, &so);
    cv.block_resolve(ph / 0.9);
}

/// REF: pulse `0.3 + 0.7 * (0.5 + 0.5 sin(2 pi p - pi/2))` in Danger (1 Hz).
pub fn strip(t: f64, v: &AlertView) -> Vec<Rgb> {
    let ph = t - v.t0;
    let k =
        0.3 + 0.7 * (0.5 + 0.5 * (ph * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2).sin());
    strip_color(p::DANGER, k)
}

pub struct AlertScene {
    pub view: AlertView,
    t: f64,
}

impl AlertScene {
    pub fn new(view: AlertView) -> Self {
        AlertScene { view, t: 0.0 }
    }
}

impl Scene for AlertScene {
    fn id(&self) -> &'static str {
        "alert"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(self.t, &self.view)
    }
}
