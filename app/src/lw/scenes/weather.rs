//! S1 weather scene: skyline world plus the time/temp/caption overlay (REF L2254-2297).

use std::borrow::Cow;

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::now_caption;
use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::{clamp, mix_lab, p, Rgb};
use crate::lw::gfx::font::{
    draw_clock, measure, text, Align, ClockCfg, ClockOpts, FontId, TextOpts,
};
use crate::lw::m;
use crate::lw::world::Sky;
use crate::lw::world::{wnorm, world_frame, Tod, WorldCtx, WorldIn, WorldOpts, WorldState, Wx};
use crate::lw::MotionHint;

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

/// The mock caption (no real data). `by_sky`: the sky was given or is what the world draws.
fn caption(o: &WorldOpts, by_sky: bool) -> &'static str {
    if o.wx == Wx::Clear && o.fx == Some(Wx::Rain) {
        return "RAIN 3PM";
    }
    if by_sky {
        return now_caption(o.sky);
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

/// Worlds with bright patterns: no caption backing rect.
const SOFT_DIM: [&str; 4] = ["coral", "tide", "flow", "lamp"];

/// REF `drawOverlay`. With `ov` the real clock, temperature and caption replace the REF mock.
pub fn draw_overlay(
    cv: &mut Canvas,
    world: &str,
    o: &WorldOpts,
    k: &ClockCfg,
    t: f64,
    ov: Option<&Overlay>,
    by_sky: bool,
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
        None => caption(o, by_sky),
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
    // Real data: the larger Glyph face.
    let hl = hl.map(|(hi, lo)| {
        let font = if ov.is_some() {
            FontId::Glyph
        } else {
            FontId::Mote
        };
        (font, format!("H{hi} L{lo}"))
    });
    let black = p::VOID;
    let soft = SOFT_DIM.contains(&world);
    if !soft && !cap.is_empty() {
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
        text(cv, *font, hl_s, 124.0, 22.0, p::TEXT, &right);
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

#[cfg(test)]
struct After(Box<dyn crate::lw::world::World>, u32);
#[cfg(test)]
impl crate::lw::world::World for After {
    fn id(&self) -> &'static str {
        self.0.id()
    }
    fn prepare(&mut self, _t: f64, _dt: f64, _o: &WorldOpts) -> bool {
        self.1 = self.1.saturating_sub(1);
        self.1 == 0
    }
    fn draw(&mut self, cv: &mut Canvas, f: &mut crate::lw::world::Fx, o: &WorldOpts) {
        self.0.draw(cv, f, o);
    }
}

/// Worlds in space or under water: strip effect `motion` adds no weather there.
const NO_SKY: [&str; 13] = [
    "orbit",
    "reef",
    "aquarium",
    "asteroidbelt",
    "cometpass",
    "icemoon",
    "marsoutpost",
    "moonbase",
    "nebuladrift",
    "pulsar",
    "ringplains",
    "stationdock",
    "twinsuns",
];

/// Longest wait for a world that is still being built before it is mounted anyway.
const HANDOVER_S: f64 = 3.0;

/// The requested world, not yet mounted.
struct Next {
    id: &'static str,
    st: WorldState,
    since: Option<f64>,
}

pub struct Weather {
    pub ctx: WeatherCtx,
    /// The mounted world (`ctx.world_id` may already name the next one).
    id: &'static str,
    st: WorldState,
    /// The mounted world has been on screen.
    drawn: bool,
    next: Option<Next>,
}

/// REF `def(c.s, {tod:'day', wx:'rain'})`: wx defaults to rain here, clear inside wnorm. A given
/// sky (simulator) names its own wx.
fn opts_in(world: &WorldIn) -> WorldOpts {
    let mut s = *world;
    s.tod = Some(s.tod.unwrap_or(Tod::Day));
    s.wx = Some(s.wx.or(s.sky.map(Sky::wx)).unwrap_or(Wx::Rain));
    wnorm(&s)
}

impl Weather {
    pub fn new(ctx: WeatherCtx) -> Self {
        let st = WorldState::new(ctx.world_id);
        Weather {
            id: ctx.world_id,
            ctx,
            st,
            drawn: false,
            next: None,
        }
    }
    /// The weather the mounted world draws.
    pub fn motion_hint(&self) -> MotionHint {
        let o = self.st.opts(&opts_in(&self.ctx.world));
        // A five-state world draws `wx`, whatever sky the sender named.
        let sky = if self.st.world.all_skies() {
            o.sky
        } else {
            Sky::from_wx(o.wx, o.wind)
        };
        MotionHint {
            sky: (!NO_SKY.contains(&self.id)).then_some(sky),
            wind: o.wind as f32,
            tod: o.tod,
            settled: true,
        }
    }
    /// The running event of the mounted world.
    pub fn event(&self) -> Option<&'static str> {
        self.st.ev.as_ref().and_then(|e| e.active_id())
    }
    /// Asks for another world; [`Weather::poll`] mounts it. The last request wins.
    pub fn set_world(&mut self, id: &'static str) {
        self.ctx.world_id = id;
        if id == self.id {
            self.next = None;
        } else if self.next.as_ref().is_none_or(|n| n.id != id) {
            self.next = Some(Next {
                id,
                st: WorldState::new(id),
                since: None,
            });
        }
    }
    /// Mounts the requested world (fresh scheduler and state) once it can draw, after
    /// `HANDOVER_S` of the weather scene being wanted (`on`) at the latest, or at once with `now`
    /// (nothing to keep on screen). `true` if it took the place of a world that has been on screen.
    pub fn poll(&mut self, world: &WorldIn, t: f64, dt: f64, on: bool, now: bool) -> bool {
        let Some(n) = &mut self.next else {
            return false;
        };
        let o = n.st.opts(&opts_in(world));
        // Off screen it is only built: nobody is waiting.
        if !on {
            n.since = None;
        }
        let late = on && t - *n.since.get_or_insert(t) >= HANDOVER_S;
        if !(n.st.world.prepare(t, dt, &o) || now || late) {
            return false;
        }
        let Some(n) = self.next.take() else {
            return false;
        };
        (self.id, self.st) = (n.id, n.st);
        std::mem::take(&mut self.drawn)
    }
    /// A stand-in world that is ready after `polls`.
    #[cfg(test)]
    pub(crate) fn set_next_world_after(&mut self, id: &'static str, polls: u32) {
        let mut st = WorldState::new(id);
        st.world = Box::new(After(st.world, polls));
        self.set_next(id, st);
    }
    #[cfg(test)]
    fn set_next(&mut self, id: &'static str, st: WorldState) {
        self.next = Some(Next {
            id,
            st,
            since: None,
        });
    }
    /// A requested world is still being built.
    pub fn waiting(&self) -> bool {
        self.next.is_some()
    }
    pub fn drawn(&self) -> bool {
        self.drawn
    }
    /// The mounted world.
    pub fn world_id(&self) -> &'static str {
        self.id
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
    fn floor_cap(&self) -> f64 {
        self.st.floor_cap()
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
    fn floor_cap(&self) -> f64 {
        self.st.floor_cap()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        let o = self.st.opts(&opts_in(&self.ctx.world));
        // While another world is being built the old one keeps moving, without events.
        let mut wc = world_ctx(&self.ctx);
        wc.paused |= self.next.is_some();
        world_frame(cv, c.t, c.dt, &mut self.st, &wc, &o, c.ev, c.amb);
        self.drawn = true;
        // A twelve-sky world has no future band, so no `+3H` either; it also draws the hail
        // showers of a storm, which the data's caption does not know about.
        let all = self.st.world.all_skies();
        let ov = self.ctx.ov.as_ref().map(|v| {
            let mut v = Cow::Borrowed(v);
            if all && v.future {
                v.to_mut().future = false;
            }
            if all && o.sky == Sky::Hail && v.caption == now_caption(Sky::Storm) {
                v.to_mut().caption = now_caption(Sky::Hail).into();
            }
            v
        });
        draw_overlay(
            cv,
            self.id,
            &o,
            &self.ctx.clock,
            c.t,
            ov.as_deref(),
            self.ctx.world.sky.is_some() || all,
        );
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::canvas::{H, W};
    use crate::lw::rng::Seq;
    use crate::lw::world::WORLD_IDS;

    #[test]
    fn motion_hint_follows_the_world() {
        for id in NO_SKY {
            assert!(WORLD_IDS.contains(&id), "{id}");
            let w = Weather::new(WeatherCtx {
                world_id: id,
                ..WeatherCtx::default()
            });
            assert_eq!(w.motion_hint().sky, None, "{id}");
        }
        let mut w = Weather::new(WeatherCtx {
            world_id: "lakeside",
            ..WeatherCtx::default()
        });
        w.ctx.world.wx = Some(Wx::Snow);
        assert_eq!(w.motion_hint().sky, Some(Sky::Snow));
    }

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
        draw_overlay(&mut cv, "", &o, &ClockCfg::default(), 0.0, Some(&ov), false);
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
    fn overlay_hi_lo_uses_glyph_face() {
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
        // Right-aligned at 124: text drawn, nothing past its edge.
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

    fn pair(id: &'static str, caption: &str) -> (Canvas, Canvas) {
        let ctx = WeatherCtx {
            world_id: id,
            world: WorldIn {
                tod: Some(Tod::Dusk),
                wx: Some(Wx::Clear),
                ..WorldIn::default()
            },
            ov: Some(Overlay {
                hi_lo: Some((25, 15)),
                ..overlay(20, caption)
            }),
            ..WeatherCtx::default()
        };
        let with = frame(&mut Weather::new(ctx.clone()));
        (with, frame(&mut WorldScene::new(ctx)))
    }

    #[test]
    fn empty_caption_draws_nothing_in_any_world() {
        for id in WORLD_IDS {
            let (a, b) = pair(id, "");
            for y in 48..H {
                for x in 0..64 {
                    let (x, y) = (x as f64, y as f64);
                    assert_eq!(a.getpx(x, y), b.getpx(x, y), "{id} {x},{y}");
                }
            }
        }
    }

    /// Faces (red) and their 1px edge (green) of a text drawn on a black canvas.
    fn face_and_edge(font: FontId, s: &str, x: f64, y: f64, align: Align) -> Canvas {
        let mut cv = Canvas::new();
        let o = TextOpts {
            align,
            outline: Some([0, 255, 0]),
            bevel: false,
            ..TextOpts::default()
        };
        text(&mut cv, font, s, x, y, [255, 0, 0], &o);
        cv
    }

    #[test]
    fn hi_lo_has_a_black_edge_in_every_world() {
        let hl = face_and_edge(FontId::Glyph, "H25 L15", 124.0, 22.0, Align::Right);
        for id in WORLD_IDS {
            let (a, _) = pair(id, "CLEAR");
            let mut edges = 0;
            for y in 0..H {
                for x in 0..W {
                    let (fx, fy) = (x as f64, y as f64);
                    match hl.getpx(fx, fy) {
                        [255, 0, 0] => assert_eq!(a.getpx(fx, fy), p::TEXT, "{id} face {x},{y}"),
                        [0, 255, 0] => {
                            edges += 1;
                            assert_eq!(a.getpx(fx, fy), p::VOID, "{id} edge {x},{y}");
                        }
                        _ => {}
                    }
                }
            }
            assert!(edges > 50);
        }
    }

    #[test]
    fn soft_worlds_change_only_glyphs_and_their_1px_edge() {
        let white = TextOpts {
            outline: Some([255; 3]),
            ..TextOpts::default()
        };
        let mut clock = Canvas::new();
        let co = ClockOpts {
            fx: white,
            ..ClockOpts::default()
        };
        let k = ClockCfg::default();
        draw_clock(&mut clock, 4.0, 4.0, 12, 0, 0, &k, 3.0, p::TEXT, &co);
        let texts = [
            clock,
            face_and_edge(FontId::Slab, "20°", 124.0, 4.0, Align::Right),
            face_and_edge(FontId::Glyph, "H25 L15", 124.0, 22.0, Align::Right),
            face_and_edge(FontId::Mote, "CLEAR", 4.0, 57.0, Align::Left),
        ];
        for id in SOFT_DIM {
            let (a, b) = pair(id, "CLEAR");
            for y in 0..H {
                for x in 0..W {
                    let (fx, fy) = (x as f64, y as f64);
                    if texts.iter().all(|c| c.getpx(fx, fy) == [0; 3]) {
                        assert_eq!(a.getpx(fx, fy), b.getpx(fx, fy), "{id} {x},{y}");
                    }
                }
            }
        }
    }

    use crate::lw::world::{Fx, World};

    /// Draws one colour; `ready_after` polls until it can draw.
    struct Slow {
        ready_after: u32,
        colour: u8,
        all: bool,
    }
    impl World for Slow {
        fn id(&self) -> &'static str {
            "slow"
        }
        fn prepare(&mut self, _t: f64, _dt: f64, _o: &WorldOpts) -> bool {
            self.ready_after = self.ready_after.saturating_sub(1);
            self.ready_after == 0
        }
        fn draw(&mut self, cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {
            cv.fb.fill(self.colour);
        }
        fn all_skies(&self) -> bool {
            self.all
        }
    }

    fn slow(ready_after: u32, colour: u8) -> WorldState {
        WorldState::with(Box::new(Slow {
            ready_after,
            colour,
            all: false,
        }))
    }

    fn mounted() -> Weather {
        let mut w = Weather::new(WeatherCtx::default());
        w.st = slow(0, 40);
        frame(&mut w);
        w
    }

    fn ask(w: &mut Weather, id: &'static str, st: WorldState) {
        w.set_next(id, st);
        assert!(w.waiting());
    }

    /// Red of a pixel clear of the overlay.
    fn shown(w: &mut Weather) -> u8 {
        frame(w).getpx(64.0, 45.0)[0]
    }

    #[test]
    fn a_world_is_mounted_when_it_is_ready() {
        let mut w = mounted();
        let old = shown(&mut w);
        ask(&mut w, "tide", slow(4, 200));
        for k in 0..3 {
            assert!(!w.poll(&WorldIn::default(), f64::from(k) * 0.1, 0.1, true, false));
            assert_eq!(shown(&mut w), old, "frame {k}");
            assert_eq!(w.world_id(), "");
        }
        assert!(w.poll(&WorldIn::default(), 0.3, 0.1, true, false));
        assert_eq!(w.world_id(), "tide");
        assert!(!w.waiting() && shown(&mut w) != old);
    }

    #[test]
    fn a_slow_world_is_waited_for_at_most_three_seconds() {
        let mut w = mounted();
        ask(&mut w, "tide", slow(u32::MAX, 200));
        assert!(!w.poll(&WorldIn::default(), 10.0, 0.1, true, false));
        assert!(!w.poll(&WorldIn::default(), 12.9, 0.1, true, false));
        assert!(w.poll(&WorldIn::default(), 13.0, 0.1, true, false));
        // With nothing to keep there is no wait at all.
        ask(&mut w, "flow", slow(u32::MAX, 200));
        assert!(!w.poll(&WorldIn::default(), 13.0, 0.1, true, true));
        assert_eq!(w.world_id(), "flow");
    }

    #[test]
    fn the_limit_counts_only_while_the_weather_is_wanted() {
        let mut w = mounted();
        ask(&mut w, "tide", slow(u32::MAX, 200));
        assert!(!w.poll(&WorldIn::default(), 0.0, 0.1, true, false));
        for t in [1.0, 20.0, 60.0] {
            assert!(!w.poll(&WorldIn::default(), t, 0.1, false, false), "{t}");
        }
        assert!(!w.poll(&WorldIn::default(), 61.0, 0.1, true, false));
        assert!(!w.poll(&WorldIn::default(), 63.9, 0.1, true, false));
        assert!(w.poll(&WorldIn::default(), 64.0, 0.1, true, false));
    }

    #[test]
    fn the_last_request_wins() {
        let mut w = mounted();
        ask(&mut w, "tide", slow(3, 200));
        ask(&mut w, "flow", slow(2, 90));
        assert!(!w.poll(&WorldIn::default(), 0.0, 0.1, true, false));
        assert!(w.poll(&WorldIn::default(), 0.1, 0.1, true, false));
        assert_eq!(w.world_id(), "flow");
        // Asking for the mounted world again drops the pending one.
        ask(&mut w, "tide", slow(1, 200));
        w.set_world("flow");
        assert!(!w.waiting());
        assert!(!w.poll(&WorldIn::default(), 0.2, 0.1, true, false));
        assert_eq!(w.world_id(), "flow");
    }

    #[test]
    fn mock_captions_name_every_sky_and_stay_left_of_the_seam() {
        let names: Vec<&str> = Sky::ALL
            .into_iter()
            .map(|k| {
                let o = wnorm(&WorldIn {
                    wx: Some(k.wx()),
                    sky: Some(k),
                    ..WorldIn::default()
                });
                let cap = caption(&o, true);
                assert_eq!(cap, now_caption(k));
                assert!(4 + measure(FontId::Mote, cap, 1) < 63, "{cap}");
                assert!(cap.chars().all(crate::lw::gfx::font::renderable), "{cap}");
                cap
            })
            .collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), Sky::ALL.len());
    }

    /// The overlay says STORM NOW; only a twelve-sky world draws the shower's hail.
    #[test]
    fn hail_in_a_storm_is_named_only_where_it_is_drawn() {
        for (all, want) in [(true, "HAIL NOW"), (false, "STORM NOW")] {
            let ctx = |caption: &str, sky| WeatherCtx {
                world: WorldIn {
                    wx: Some(Wx::Storm),
                    sky: Some(sky),
                    ..WorldIn::default()
                },
                ov: Some(overlay(20, caption)),
                ..WeatherCtx::default()
            };
            let draw = |c| {
                let mut w = Weather::new(c);
                w.st = WorldState::with(Box::new(Slow {
                    ready_after: 0,
                    colour: 40,
                    all,
                }));
                frame(&mut w).fb.to_vec()
            };
            assert!(
                draw(ctx("STORM NOW", Sky::Hail)) == draw(ctx(want, Sky::Storm)),
                "{all}"
            );
        }
    }
}
