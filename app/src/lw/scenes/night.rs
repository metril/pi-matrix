//! S14 night scene (REF L3173).

use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::{hex, Rgb};
use crate::lw::gfx::font::{draw_clock, text, ClockCfg, ClockOpts, FontId, TextOpts};
use crate::lw::m;

pub const BRIGHT: f64 = 0.65;
pub const LINT: u32 = 0x60;
pub const NOFLOOR: bool = true;

const NSTARS: [[f64; 2]; 6] = [
    [8.0, 10.0],
    [26.0, 5.0],
    [88.0, 7.0],
    [100.0, 52.0],
    [120.0, 40.0],
    [14.0, 36.0],
];
const STAR: Rgb = hex("#ff6a20");
const DIM: Rgb = hex("#a02000");

/// Clock time shown by the scene.
#[derive(Clone, Copy, Debug)]
pub struct NightClock {
    pub hh: i32,
    pub mm: i32,
    pub ss: i32,
    pub cfg: ClockCfg,
    /// Today's high in the display unit; `None` hides the high readout and its icon.
    pub hi: Option<i32>,
    /// Moon phase 0..1 (0 new, 0.5 full).
    pub moon_phase: f64,
}

impl NightClock {
    /// REF's hardcoded mock (23:10, H14, phase 0.29); used by parity and tests only.
    pub fn reference(t: f64) -> Self {
        NightClock {
            hh: 23,
            mm: 10,
            ss: ((36 + m::floor(t) as i64) % 60) as i32,
            cfg: ClockCfg::default(),
            hi: Some(14),
            moon_phase: 0.29,
        }
    }
}

pub fn render(cv: &mut Canvas, t: f64, clk: &NightClock) {
    let cyc = (m::floor(t / 10.0) as i64 % NSTARS.len() as i64) as usize;
    let within = t % 10.0;
    for (k, s) in NSTARS.iter().enumerate() {
        let a = if k == cyc && within < 1.2 { 0.35 } else { 1.0 };
        cv.px(s[0], s[1], STAR, a);
    }
    let fx = TextOpts {
        glow: true,
        glow_color: Some(DIM),
        bevel: false,
        ..TextOpts::default()
    };
    let o = ClockOpts {
        center: true,
        scale: 2,
        steady: true,
        since: f64::INFINITY,
        fx,
    };
    draw_clock(
        cv,
        64.0,
        15.0,
        clk.hh,
        clk.mm,
        clk.ss,
        &clk.cfg,
        t,
        hex("#ff4a10"),
        &o,
    );
    cv.moon_disc(
        108.0,
        3.0,
        12,
        clk.moon_phase,
        hex("#ffb070"),
        Some(hex("#601000")),
        1.0,
    );
    if let Some(hi) = clk.hi {
        cv.sprite(
            &["..s.....", ".sss.cc.", "..s.cccc", "..cccccc", "..cccccc"],
            &[('s', STAR), ('c', DIM)],
            4.0,
            51.0,
            false,
            1.0,
        );
        text(
            cv,
            FontId::Mote,
            &format!("H{hi}"),
            15.0,
            52.0,
            DIM,
            &TextOpts::default(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_blink_and_clock() {
        let (mut a, mut b) = (Canvas::new(), Canvas::new());
        render(&mut a, 0.5, &NightClock::reference(0.5));
        render(&mut b, 5.0, &NightClock::reference(5.0));
        assert_ne!(a.getpx(8.0, 10.0), b.getpx(8.0, 10.0));
        assert_eq!(b.getpx(8.0, 10.0), STAR);
        assert!(a.fb.iter().any(|&v| v != 0));
    }

    #[test]
    fn no_high_draws_nothing_there() {
        let (mut a, mut b) = (Canvas::new(), Canvas::new());
        let mut n = NightClock::reference(0.5);
        render(&mut a, 0.5, &n);
        n.hi = None;
        render(&mut b, 0.5, &n);
        assert_ne!(a.fb, b.fb);
        assert_eq!(b.getpx(5.0, 52.0), Rgb::default());
    }
}
