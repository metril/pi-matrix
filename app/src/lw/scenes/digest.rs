//! Home digest card (REF sentinel phase 12..18 s): up to 3 cards (garage, windows).
//! Layout: a leading garage card is wide (x4 w58) and the rest are narrow (x66/x96 w28); without
//! a garage the narrow cards sit at x4/x34/x66. Parity: `sc-sentinel-t15`. Seam-safe for
//! 64-character labels (text is cut to its card).

use super::banner::{fit, WINICON};
use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{parse_rfc3339, LwData};
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{hex, p, Rgb};
use crate::lw::gfx::font::{text, Align, FontId, TextOpts};
use std::time::Instant;

/// REF `GAR2`.
const GAR2: [&str; 10] = [
    "..............",
    "..############",
    ".##..........#",
    ".#############",
    ".#...........#",
    ".#############",
    ".#.....#.....#",
    ".#.....#.....#",
    ".#.....#.....#",
    ".#.....#.....#",
];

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
        let h = d.house(now)?;
        let mut cards = Vec::new();
        if let Some(g) = h.garage.iter().find(|g| g.open == Some(true)) {
            let a = match g.since.as_deref().and_then(parse_rfc3339) {
                Some(s) => {
                    let mins = ((utc_s - s as f64) / 60.0).max(0.0) as i64;
                    match mins {
                        0..=59 => format!("{mins}M"),
                        60..=1439 => format!("{}H", mins / 60),
                        _ => format!("{}D", (mins / 1440).min(99)),
                    }
                }
                None => "OPEN".into(),
            };
            cards.push(DigestCard {
                icon: DigestIcon::Garage,
                a,
                b: "GARAGE".into(),
            });
        }
        for w in h.windows.iter().filter(|w| w.open == Some(true)) {
            if cards.len() == 3 {
                break;
            }
            let init: String = w.initial.chars().take(2).collect::<String>().to_uppercase();
            cards.push(DigestCard {
                icon: DigestIcon::Window,
                a: if init.is_empty() { "?".into() } else { init },
                b: "WINDOW".into(),
            });
        }
        if cards.is_empty() {
            return None;
        }
        Some(DigestView { cards, t0: 0.0 })
    }
}

/// REF sentinel digest branch; `t - v.t0` drives the icon bob.
pub fn render(cv: &mut Canvas, t: f64, v: &DigestView) {
    let q = t - v.t0;
    let mote = |cv: &mut Canvas, s: &str, x: f64, y: f64, c: Rgb, al: Align| {
        text(
            cv,
            FontId::Mote,
            s,
            x,
            y,
            c,
            &TextOpts {
                align: al,
                ..TextOpts::default()
            },
        );
    };
    mote(cv, "HOME DIGEST", 4.0, 3.0, p::TEXT2, Align::Left);
    let wide0 = v
        .cards
        .first()
        .is_some_and(|c| c.icon == DigestIcon::Garage);
    let slots: [(f64, i32); 3] = if wide0 {
        [(4.0, 58), (66.0, 28), (96.0, 28)]
    } else {
        [(4.0, 28), (34.0, 28), (66.0, 28)]
    };
    for (i, (card, &(x0, cw))) in v.cards.iter().zip(slots.iter()).enumerate() {
        let bob = ((crate::lw::m::floor(q * 2.0) as i64 + i as i64) % 2) as f64;
        let wide = cw > 40;
        let (ic, iw): (&[&str], i32) = match card.icon {
            DigestIcon::Garage => (&GAR2, 14),
            DigestIcon::Window => (&WINICON, 12),
        };
        let mx = if wide {
            x0 + 32.0
        } else {
            x0 + (cw >> 1) as f64
        };
        let cwf = cw as f64;
        cv.rect(x0, 12.0, cw, 46, hex("#14203a"), 1.0);
        cv.hl(x0 + 1.0, 12.0, cw - 2, p::STRUCTURE, 1.0);
        cv.hl(x0 + 1.0, 57.0, cw - 2, p::STRUCTURE, 1.0);
        cv.vl(x0, 13.0, 44, p::STRUCTURE, 1.0);
        cv.vl(x0 + cwf - 1.0, 13.0, 44, p::STRUCTURE, 1.0);
        let col = if i == 0 { p::WARN } else { p::TEXT2 };
        let (sx, sy) = if wide {
            (x0 + 10.0, 28.0 + bob)
        } else {
            (x0 + (cw >> 1) as f64 - (iw >> 1) as f64, 18.0 + bob)
        };
        cv.sprite(ic, &[('#', col)], sx, sy, false, 1.0);
        let al = if wide { Align::Left } else { Align::Center };
        // Wide text runs x36..62; narrow text is cut to the card.
        let maxw = if wide { 26 } else { cw as usize - 2 };
        mote(cv, &fit(FontId::Mote, &card.a, maxw), mx, 38.0, p::TEXT, al);
        mote(
            cv,
            &fit(FontId::Mote, &card.b, maxw),
            mx,
            47.0,
            p::TEXT2,
            al,
        );
        for (dx, dy) in [(4.0, 15.0), (3.0, 15.0), (4.0, 16.0), (3.0, 16.0)] {
            cv.px(x0 + cwf - dx, dy, p::WARN, 1.0);
        }
    }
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
