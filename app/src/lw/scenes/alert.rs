//! P0 takeover (REF sentinel phase 6..12 s): pulsing Danger field, `bigIcon`, two text lines,
//! SINCE timer, block-resolve entry. TODO(B): port `bigIcon` (bell/droplet/battery), `P0S`,
//! `fmtTime`, `blockResolve`. Parity: `sc-sentinel-t8`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{p, Rgb};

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

/// TODO(B): REF sentinel P0 branch; `p = t - v.t0`, block resolve over the first 0.9 s.
pub fn render(cv: &mut Canvas, t: f64, v: &AlertView) {
    let _ = (cv, t, v);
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
