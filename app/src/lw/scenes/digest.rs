//! Home digest card (REF sentinel phase 12..18 s): up to 3 cards (garage, windows).
//! TODO(B): port `GAR2`/`WINICON` sprites and the card layout (wide card x4 w58, narrow cards
//! x66/x96 w28). Parity: `sc-sentinel-t15`. Seam-safe for 64-character labels.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{p, Rgb};
use std::time::Instant;

pub const NICE: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DigestIcon {
    Garage,
    Window,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DigestCard {
    pub icon: DigestIcon,
    /// Top line (REF `23M`, `BR`).
    pub a: String,
    /// Bottom line (REF `GARAGE`, `WINDOW`).
    pub b: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DigestView {
    /// 1..=3 cards (REF 3).
    pub cards: Vec<DigestCard>,
    /// Scene time at which the card started (REF 12).
    pub t0: f64,
}

impl DigestView {
    pub fn from_ref() -> Self {
        let c = |icon, a: &str, b: &str| DigestCard {
            icon,
            a: a.into(),
            b: b.into(),
        };
        DigestView {
            cards: vec![
                c(DigestIcon::Garage, "23M", "GARAGE"),
                c(DigestIcon::Window, "BR", "WINDOW"),
                c(DigestIcon::Window, "KT", "WINDOW"),
            ],
            t0: 12.0,
        }
    }

    /// Open garage (minutes open) and open windows (initials) from the house block, as many as fit.
    /// `None` when nothing is open or the block is missing/stale.
    pub fn from_data(d: &LwData, now: Instant, utc_s: f64) -> Option<Self> {
        // TODO(B): garage `since` -> minutes, windows -> initial + `WINDOW`.
        let _ = (d.house(now)?, utc_s);
        None
    }
}

/// TODO(B): REF sentinel digest branch.
pub fn render(cv: &mut Canvas, t: f64, v: &DigestView) {
    let _ = (cv, t, v);
}

pub struct DigestScene {
    pub view: DigestView,
}

impl DigestScene {
    pub fn new(view: DigestView) -> Self {
        DigestScene { view }
    }
}

impl Scene for DigestScene {
    fn id(&self) -> &'static str {
        "digest"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_color(p::WARN, 0.12)
    }
}
