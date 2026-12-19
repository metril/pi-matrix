//! S1 weather scene: skyline world plus the time/temp/caption overlay (REF L2254-2297).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::{clamp, mix_lab, p, Rgb};
use crate::lw::gfx::font::{
    draw_clock, measure, text, Align, ClockCfg, ClockOpts, FontId, TextOpts,
};
use crate::lw::m;
use crate::lw::world::{wnorm, world_frame, Tod, WorldCtx, WorldIn, WorldOpts, WorldState, Wx};

/// Inputs of the weather scene (REF `c.s`).
#[derive(Clone, Default)]
pub struct WeatherCtx {
    /// World to mount (`""` or unknown = skyline); fixed for the life of the scene.
    pub world_id: &'static str,
    pub world: WorldIn,
    /// REF `nightPlaylist`.
    pub night_playlist: bool,
    /// REF `pauseEvents`.
    pub paused: bool,
    /// REF `forceEvent` (an event id of the mounted world).
    pub force: Option<&'static str>,
    /// REF `triggerEvent`: a change fires a random event.
    pub trigger: Option<u64>,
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
    /// Seconds since the last second boundary (`INFINITY` = no digit roll).
    pub frac: f64,
    pub temp: Option<i32>,
    /// Canonical Celsius of `temp` (colour is by C whatever the display unit).
    pub temp_c: Option<f64>,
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
    let since = ov.map_or(f64::INFINITY, |v| v.frac);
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
        since,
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
            Some(tmp) => (
                format!("{tmp}°"),
                temp_color(v.temp_c.unwrap_or(tmp as f64)),
                v.hi_lo,
                v.future,
            ),
            None => ("--°".to_string(), p::TEXT2, None, v.future),
        },
    };
    text(cv, FontId::Slab, &temp_s, 124.0, 4.0, temp_c, &right);
    if let Some((hi, lo)) = hl {
        // Real data: the larger Glyph face, no outline (legible through the diffuser).
        let (font, opts) = if ov.is_some() {
            (
                FontId::Glyph,
                TextOpts {
                    align: Align::Right,
                    ..TextOpts::default()
                },
            )
        } else {
            (FontId::Mote, right)
        };
        text(
            cv,
            font,
            &format!("H{hi} L{lo}"),
            124.0,
            22.0,
            p::TEXT,
            &opts,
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

fn world_ctx(c: &WeatherCtx) -> WorldCtx<'_> {
    WorldCtx {
        night_playlist: c.night_playlist,
        paused: c.paused,
        demo: false,
        force: c.force,
        trigger: c.trigger,
    }
}

pub struct Weather {
    pub ctx: WeatherCtx,
    st: WorldState,
}

impl Weather {
    pub fn new(ctx: WeatherCtx) -> Self {
        let st = WorldState::new(ctx.world_id);
        Weather { ctx, st }
    }
    /// The running event of the mounted world.
    pub fn event(&self) -> Option<&'static str> {
        self.st.ev.as_ref().and_then(|e| e.active_id())
    }
    /// Mounts a fresh world (new scheduler and state).
    pub fn set_world(&mut self, id: &'static str) {
        self.ctx.world_id = id;
        self.st = WorldState::new(id);
    }
    /// Lets the same forced event fire again.
    pub fn rearm_force(&mut self) {
        if let Some(e) = self.st.ev.as_mut() {
            e.rearm_force();
        }
    }
    /// Pushes the scheduler and the running event back by `secs` (time spent off screen).
    pub fn shift(&mut self, secs: f64) {
        if let Some(e) = self.st.ev.as_mut() {
            e.shift(secs);
        }
    }
}

/// REF `scenes['world:<id>']`: a bare world (no overlay, no REF input defaults). Used by parity and the bench.
pub struct WorldScene {
    pub ctx: WeatherCtx,
    st: WorldState,
}

impl WorldScene {
    pub fn new(ctx: WeatherCtx) -> Self {
        let st = WorldState::new(ctx.world_id);
        WorldScene { ctx, st }
    }
}

impl Scene for WorldScene {
    fn id(&self) -> &'static str {
        "world"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            strip_rows: Some((38, 44)),
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        let o = wnorm(&self.ctx.world);
        let wc = world_ctx(&self.ctx);
        world_frame(cv, c.t, c.dt, &mut self.st, &wc, &o, c.ev, c.amb);
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}

impl Scene for Weather {
    fn id(&self) -> &'static str {
        "weather"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            strip_rows: Some((38, 44)),
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        // REF `def(c.s, {tod:'day', wx:'rain'})`: wx defaults to rain here, clear inside wnorm.
        let mut s = self.ctx.world;
        s.tod = Some(s.tod.unwrap_or(Tod::Day));
        s.wx = Some(s.wx.unwrap_or(Wx::Rain));
        let o = wnorm(&s);
        let wc = world_ctx(&self.ctx);
        world_frame(cv, c.t, c.dt, &mut self.st, &wc, &o, c.ev, c.amb);
        draw_overlay(cv, &o, &self.ctx.clock, c.t, self.ctx.ov.as_ref());
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::canvas::{H, W};

    fn lit(cv: &Canvas, c: Rgb) -> usize {
        let mut n = 0;
        for y in 0..H {
            for x in 0..W {
                n += usize::from(cv.getpx(x as f64, y as f64) == c);
            }
        }
        n
    }

    fn render(ov: Overlay) -> Canvas {
        let mut cv = Canvas::new();
        let o = wnorm(&WorldIn::default());
        draw_overlay(&mut cv, &o, &ClockCfg::default(), 0.0, Some(&ov));
        cv
    }

    #[test]
    fn overlay_temp_colour_follows_celsius_not_display_unit() {
        // 21 C shown as 70 F: coloured as 21 C, not as 70 degrees.
        let ov = Overlay {
            hh: 12,
            mm: 0,
            ss: 0,
            frac: f64::INFINITY,
            temp: Some(70),
            temp_c: Some(21.0),
            hi_lo: None,
            caption: "CLEAR".into(),
            future: false,
        };
        let cv = render(ov.clone());
        assert!(lit(&cv, temp_color(21.0)) > 0);
        assert_eq!(lit(&cv, temp_color(70.0)), 0);
    }

    #[test]
    fn overlay_hi_lo_uses_unoutlined_glyph_face() {
        let ov = Overlay {
            hh: 12,
            mm: 0,
            ss: 0,
            frac: f64::INFINITY,
            temp: Some(20),
            temp_c: Some(20.0),
            hi_lo: Some((25, 15)),
            caption: String::new(),
            future: false,
        };
        let a = render(ov.clone());
        let b = render(Overlay { hi_lo: None, ..ov });
        // Right-aligned at 124 and clear of the seam (x 128+): text drawn, nothing past x 124.
        let mut drawn = false;
        for y in 20..32 {
            for x in 0..W {
                let (pa, pb) = (a.getpx(x as f64, y as f64), b.getpx(x as f64, y as f64));
                drawn |= pa != pb;
                assert!(x <= 124 || pa == pb, "pixel past the right edge at {x},{y}");
            }
        }
        assert!(drawn);
        assert!(lit(&a, p::TEXT) > lit(&b, p::TEXT));
    }
}
