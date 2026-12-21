//! S1 weather scene: skyline world plus the time/temp/caption overlay (REF L2254-2297).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{Canvas, W};
use crate::lw::gfx::color::{clamp, mix_lab, p, Rgb};
use crate::lw::gfx::font::{
    clock_box, draw_clock, height, measure, measure_stable, text, Align, ClockCfg, ClockOpts,
    FontId, TextOpts,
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

/// Worlds whose background is softly darkened around the overlay text.
const SOFT_DIM: [&str; 4] = ["coral", "tide", "flow", "lamp"];
/// Background brightness next to the text.
const DIM_MIN: f64 = 0.6;
/// Distance over which the dimming fades out.
const DIM_R: f64 = 6.0;
/// Corner rounding of the text boxes.
const DIM_CORNER: f64 = 4.0;

/// Text box `[x0, x1) x [y0, y1)`.
type TextBox = [f64; 4];

/// The box of a `w` x `h` element at (`x`, `y`) plus its 1px outline; `None` when nothing is drawn.
fn text_box(x: f64, y: f64, w: usize, h: usize) -> Option<TextBox> {
    (w > 0).then_some([x - 1.0, y - 1.0, x + w as f64 + 1.0, y + h as f64 + 1.0])
}

/// Darkens the background by rounded distance to the nearest text box (REF `softDim`).
fn soft_dim(cv: &mut Canvas, boxes: &[Option<TextBox>]) {
    for (i, px) in cv.fb.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let (x, y) = ((i % W) as f64, (i / W) as f64);
        let mut d = DIM_R;
        for &[x0, y0, x1, y1] in boxes.iter().flatten() {
            let (xa, ya, xb, yb) = (x0, y0, x1 - 1.0, y1 - 1.0);
            let r = DIM_CORNER.min((xb - xa) / 2.0).min((yb - ya) / 2.0);
            let dx = (xa + r - x).max(x - (xb - r)).max(0.0);
            let dy = (ya + r - y).max(y - (yb - r)).max(0.0);
            d = d.min((m::sqrt(dx * dx + dy * dy) - r).max(0.0));
        }
        if d >= DIM_R {
            continue;
        }
        let u = 1.0 - d / DIM_R;
        let k = 1.0 - (1.0 - DIM_MIN) * u * u;
        for v in px {
            *v = (f64::from(*v) * k + 0.5) as u8;
        }
    }
}

/// REF `drawOverlay`. With `ov` the real clock, temperature and caption replace the REF mock.
pub fn draw_overlay(
    cv: &mut Canvas,
    world: &str,
    o: &WorldOpts,
    k: &ClockCfg,
    t: f64,
    ov: Option<&Overlay>,
) {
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
    let right = TextOpts {
        align: Align::Right,
        outline: Some(p::VOID),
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
    // Real data: the larger Glyph face, no outline (legible through the diffuser).
    let hl = hl.map(|(hi, lo)| {
        let font = if ov.is_some() {
            FontId::Glyph
        } else {
            FontId::Mote
        };
        (font, format!("H{hi} L{lo}"))
    });
    let black = p::VOID;
    if SOFT_DIM.contains(&world) {
        let right_box = |font, s: &str, y| {
            let w = measure_stable(font, s);
            text_box(124.0 - w as f64, y, w, height(font))
        };
        let (cw, ch) = clock_box(hh, k);
        let cap_w = if cap.trim().is_empty() {
            0
        } else {
            measure_stable(FontId::Mote, cap)
        };
        soft_dim(
            cv,
            &[
                text_box(4.0, 4.0, cw, ch),
                right_box(FontId::Slab, &temp_s, 4.0),
                hl.as_ref().and_then(|(f, s)| right_box(*f, s, 22.0)),
                future
                    .then(|| right_box(FontId::Mote, "+3H", 38.0))
                    .flatten(),
                text_box(4.0, 57.0, cap_w, height(FontId::Mote)),
            ],
        );
    } else {
        cv.rect(
            2.0,
            55.0,
            measure(FontId::Mote, cap, 1) as i32 + 4,
            9,
            black,
            0.38,
        );
    }
    let co = ClockOpts {
        fx: TextOpts {
            outline: Some(black),
            ..TextOpts::default()
        },
        since,
        ..ClockOpts::default()
    };
    draw_clock(cv, 4.0, 4.0, hh, mm, ss, k, t, p::TEXT, &co);
    text(cv, FontId::Slab, &temp_s, 124.0, 4.0, temp_c, &right);
    if let Some((font, hl_s)) = &hl {
        let opts = if ov.is_some() {
            TextOpts {
                align: Align::Right,
                ..TextOpts::default()
            }
        } else {
            right
        };
        text(cv, *font, hl_s, 124.0, 22.0, p::TEXT, &opts);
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
        draw_overlay(
            cv,
            self.ctx.world_id,
            &o,
            &self.ctx.clock,
            c.t,
            self.ctx.ov.as_ref(),
        );
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::canvas::H;
    use crate::lw::rng::Seq;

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
        draw_overlay(&mut cv, "", &o, &ClockCfg::default(), 0.0, Some(&ov));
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

    const SOFT: [&str; 4] = ["coral", "tide", "flow", "lamp"];

    fn overlay(temp: i32, caption: &str) -> Overlay {
        Overlay {
            hh: 12,
            mm: 0,
            ss: 0,
            frac: f64::INFINITY,
            temp: Some(temp),
            temp_c: Some(20.0),
            hi_lo: None,
            caption: caption.into(),
            future: false,
        }
    }

    fn frame(scene: &mut dyn Scene) -> Canvas {
        let mut cv = Canvas::new();
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        let mut c = FrameCtx {
            t: 3.0,
            dt: 0.05,
            ev: &mut ev,
            amb: &mut amb,
            synced: true,
        };
        scene.draw(&mut cv, &mut c);
        cv
    }

    #[test]
    fn empty_caption_leaves_the_world_untouched() {
        for id in SOFT {
            let world = WorldIn {
                tod: Some(Tod::Dusk),
                wx: Some(Wx::Clear),
                ..WorldIn::default()
            };
            let ctx = WeatherCtx {
                world_id: id,
                world,
                ov: Some(overlay(20, "")),
                ..WeatherCtx::default()
            };
            let a = frame(&mut Weather::new(ctx.clone()));
            let b = frame(&mut WorldScene::new(ctx));
            for y in 48..H {
                for x in 0..64 {
                    let (x, y) = (x as f64, y as f64);
                    assert_eq!(a.getpx(x, y), b.getpx(x, y), "{id} {x},{y}");
                }
            }
        }
    }

    /// Overlay text on a flat grey canvas, so any change outside the glyphs is the dimming.
    fn on_grey(id: &str, ov: &Overlay) -> Canvas {
        let mut cv = Canvas::new();
        cv.fb.fill(200);
        let o = wnorm(&WorldIn::default());
        draw_overlay(&mut cv, id, &o, &ClockCfg::default(), 0.0, Some(ov));
        cv
    }

    #[test]
    fn soft_dim_hugs_the_text_without_hard_edges() {
        for id in SOFT {
            let cv = on_grey(id, &overlay(20, "CLEAR"));
            // Glyph boxes plus outline: clock, temperature, caption.
            let boxes = [(3, 3, 57, 20), (96, 3, 125, 20), (3, 56, 26, 63)];
            let v = |x: usize, y: usize| {
                let inside = boxes
                    .iter()
                    .any(|&(x0, y0, x1, y1)| x >= x0 && x < x1 && y >= y0 && y < y1);
                (!inside).then(|| i32::from(cv.getpx(x as f64, y as f64)[0]))
            };
            for y in 0..H {
                for x in 0..W {
                    let Some(a) = v(x, y) else { continue };
                    for b in [(x + 1, y), (x, y + 1)] {
                        if b.0 < W && b.1 < H {
                            if let Some(b) = v(b.0, b.1) {
                                assert!((a - b).abs() <= 30, "{id}: step at {x},{y}: {a} {b}");
                            }
                        }
                    }
                }
            }
            assert!(v(12, 55).unwrap() < 160, "{id}: caption not dimmed");
            assert!(v(12, 20).unwrap() < 160, "{id}: clock not dimmed");
            assert_eq!(v(12, 40), Some(200));
            assert_eq!(v(70, 55), Some(200));
            // A digit change does not move the dimming.
            let other = on_grey(id, &overlay(11, "CLEAR"));
            for x in 80..W {
                assert_eq!(cv.getpx(x as f64, 21.0), other.getpx(x as f64, 21.0));
            }
        }
    }
}
