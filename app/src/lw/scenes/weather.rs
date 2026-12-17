//! S1 weather scene: skyline world plus the time/temp/caption overlay (REF L2254-2297).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::{clamp, mix_lab, p, Rgb};
use crate::lw::gfx::font::{
    draw_clock, measure, text, Align, ClockCfg, ClockOpts, FontId, TextOpts,
};
use crate::lw::m;
use crate::lw::world::{wnorm, world_frame, Tod, WorldCtx, WorldIn, WorldOpts, WorldState, Wx};

/// Inputs of the weather scene (REF `c.s`, world id fixed to skyline for now).
#[derive(Clone, Default)]
pub struct WeatherCtx {
    pub world: WorldIn,
    pub clock: ClockCfg,
    /// Real clock/temperature overlay; `None` draws the REF mock.
    pub ov: Option<Overlay>,
}

/// Real-data overlay replacing the REF mock text.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub hh: i32,
    pub mm: i32,
    pub ss: i32,
    pub temp: Option<i32>,
    pub hi_lo: Option<(i32, i32)>,
    pub caption: String,
    pub future: bool,
}

/// (temp, high/low) per condition (REF `WX`).
fn wx_table(w: Wx) -> (i32, (i32, i32)) {
    match w {
        Wx::Clear => (21, (21, 12)),
        Wx::Rain => (12, (17, 9)),
        Wx::Snow => (-3, (-1, -6)),
        Wx::Cloudy => (16, (18, 11)),
        Wx::Storm => (13, (16, 10)),
    }
}

/// (hh, mm, temp offset) per time of day (REF `TOD`).
fn tod_clock(t: Tod) -> (i32, i32, i32) {
    match t {
        Tod::Day => (7, 42, 0),
        Tod::Dusk => (19, 42, -4),
        Tod::Night => (23, 10, -9),
    }
}

fn caption(o: &WorldOpts) -> &'static str {
    if o.wx == Wx::Clear && o.fx == Some(Wx::Rain) {
        return "RAIN 3PM";
    }
    match o.wx {
        Wx::Clear => "CLEAR",
        Wx::Cloudy => "CLOUDY",
        Wx::Rain => "RAIN NOW",
        Wx::Snow => "SNOW NOW",
        Wx::Storm => "STORM NOW",
    }
}

/// REF `tempColor`.
pub fn temp_color(tc: f64) -> Rgb {
    if tc <= 0.0 {
        p::ACCENT
    } else if tc < 20.0 {
        mix_lab(p::ACCENT, p::TEXT, tc / 20.0)
    } else {
        mix_lab(p::TEXT, p::DUSK1, clamp((tc - 20.0) / 10.0, 0.0, 1.0))
    }
}

/// REF `drawOverlay`. With `ov` the real clock, temperature and caption replace the REF mock.
pub fn draw_overlay(cv: &mut Canvas, o: &WorldOpts, k: &ClockCfg, t: f64, ov: Option<&Overlay>) {
    let (hh, mm, dt) = tod_clock(o.tod);
    let (wt, (h, l)) = wx_table(o.wx);
    let (hh, mm, ss) = match ov {
        Some(v) => (v.hh, v.mm, v.ss),
        None => (hh, mm, ((36 + m::floor(t) as i64) % 60) as i32),
    };
    let cap = match ov {
        Some(v) => v.caption.as_str(),
        None => caption(o),
    };
    let black = p::VOID;
    cv.rect(
        2.0,
        55.0,
        measure(FontId::Mote, cap, 1) as i32 + 4,
        9,
        black,
        0.38,
    );
    let co = ClockOpts {
        fx: TextOpts {
            outline: Some(black),
            ..TextOpts::default()
        },
        ..ClockOpts::default()
    };
    draw_clock(cv, 4.0, 4.0, hh, mm, ss, k, t, p::TEXT, &co);
    let right = TextOpts {
        align: Align::Right,
        outline: Some(black),
        ..TextOpts::default()
    };
    let (temp_s, temp_c, hl, future) = match ov {
        None => {
            let tmp = wt + dt;
            (
                format!("{tmp}°"),
                temp_color(tmp as f64),
                Some((h + dt, l + dt)),
                o.fx.is_some(),
            )
        }
        Some(v) => match v.temp {
            Some(tmp) => (format!("{tmp}°"), temp_color(tmp as f64), v.hi_lo, v.future),
            None => ("--°".to_string(), p::TEXT2, None, v.future),
        },
    };
    text(cv, FontId::Slab, &temp_s, 124.0, 4.0, temp_c, &right);
    if let Some((hi, lo)) = hl {
        text(
            cv,
            FontId::Mote,
            &format!("H{hi} L{lo}"),
            124.0,
            22.0,
            p::TEXT,
            &right,
        );
    }
    if future {
        text(cv, FontId::Mote, "+3H", 124.0, 38.0, p::TEXT2, &right);
    }
    let left = TextOpts {
        outline: Some(black),
        ..TextOpts::default()
    };
    text(cv, FontId::Mote, cap, 4.0, 57.0, p::TEXT, &left);
}

pub struct Weather {
    pub ctx: WeatherCtx,
    st: WorldState,
}

impl Weather {
    pub fn new(ctx: WeatherCtx) -> Self {
        Weather {
            ctx,
            st: WorldState::default(),
        }
    }
}

impl Scene for Weather {
    fn id(&self) -> &'static str {
        "weather"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        // REF `def(c.s, {tod:'day', wx:'rain'})`: wx defaults to rain here, clear inside wnorm.
        let mut s = self.ctx.world;
        s.tod = Some(s.tod.unwrap_or(Tod::Day));
        s.wx = Some(s.wx.unwrap_or(Wx::Rain));
        let o = wnorm(&s);
        let wc = WorldCtx {
            night_playlist: false,
        };
        world_frame(cv, c.t, c.dt, &mut self.st, &wc, &o, c.ev, c.amb);
        draw_overlay(cv, &o, &self.ctx.clock, c.t, self.ctx.ov.as_ref());
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}
