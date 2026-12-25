//! The [`World`] trait, its inputs and the REF `worldFrame` pipeline.

use super::events::ev_tick;
pub use super::events::{Act, EvDef, EvQ, EvState};
use super::gfx::canvas::{bayer, Canvas, H, W};
use super::gfx::color::clamp;
use super::m;
use super::rng::Rand;
use std::marker::PhantomData;

pub mod sky;
pub use sky::Sky;

/// Set by the device engine: worlds with heavy one-off init may seed on a background thread
/// (the ev RNG stream is consumed identically on the render thread).
pub static ASYNC_INIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tod {
    Day,
    Dusk,
    Night,
}

impl Tod {
    /// REF TOD table: (el, bx, by).
    pub fn params(self) -> (f64, f64, f64) {
        match self {
            Tod::Day => (0.72, 62.0, 12.0),
            Tod::Dusk => (0.12, 104.0, 41.0),
            Tod::Night => (-0.45, 60.0, 14.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wx {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Storm,
}

/// Raw world state (REF `wnorm` input); `None` = undefined.
#[derive(Clone, Copy, Default)]
pub struct WorldIn {
    pub tod: Option<Tod>,
    pub wx: Option<Wx>,
    pub wind: Option<f64>,
    pub haze: Option<f64>,
    pub lights: Option<bool>,
    pub future: Option<Wx>,
    pub future_wind: Option<f64>,
    pub sky: Option<Sky>,
}

/// REF `wnorm` result.
#[derive(Clone, Copy, Debug)]
pub struct WorldOpts {
    pub tod: Tod,
    pub wx: Wx,
    pub wind: f64,
    pub haze: f64,
    pub lights: bool,
    pub fx: Option<Wx>,
    pub fwind: Option<f64>,
    /// Read only by worlds that draw all twelve skies.
    pub sky: Sky,
}

/// REF `wnorm` (unknown or missing wx falls back to clear).
pub fn wnorm(s: &WorldIn) -> WorldOpts {
    let wx = s.wx.unwrap_or(Wx::Clear);
    let tod = s.tod.unwrap_or(Tod::Day);
    let wind = match s.wind {
        None => {
            if wx == Wx::Storm {
                30.0
            } else {
                7.0
            }
        }
        Some(w) => clamp(w, 0.0, 40.0),
    };
    WorldOpts {
        tod,
        wx,
        wind,
        haze: match s.haze {
            None => 0.1,
            Some(h) => clamp(h, 0.0, 1.0),
        },
        lights: s.lights.unwrap_or(tod != Tod::Day),
        fx: s.future.filter(|f| *f != wx),
        fwind: s.future_wind.map(|w| clamp(w, 0.0, 40.0)),
        sky: s.sky.unwrap_or_else(|| Sky::from_wx(wx, wind)),
    }
}

/// REF `c.s` fields the world layer reads.
#[derive(Clone, Copy, Default)]
pub struct WorldCtx<'a> {
    /// REF `nightPlaylist`: amber LUT, night-capable events only, x3 means.
    pub night_playlist: bool,
    /// REF `pauseEvents`: timers and the running event freeze.
    pub paused: bool,
    /// REF `eventRate === 'demo'`.
    pub demo: bool,
    /// REF `forceEvent`: starts that event once per value change, ignoring `ok` and cool-down.
    pub force: Option<&'a str>,
    /// REF `triggerEvent`: any change of value fires a random event (the first value is a baseline).
    pub trigger: Option<u64>,
}

/// Per-frame inputs of a world draw. `ev` = crypto stream (`u()`), `amb` = `Math.random` (`frac()`).
pub struct Fx<'a> {
    pub t: f64,
    /// Raw frame step (REF `c.dt`); worlds clamp it themselves (`min(0.1, dt)`).
    pub dt: f64,
    pub ev: &'a mut dyn Rand,
    pub amb: &'a mut dyn Rand,
    /// The running event (REF `evOf`); `None` during the future blend and while idle.
    pub act: Option<&'a Act>,
}

impl Fx<'_> {
    /// REF `evOf(c, id)`.
    pub fn ev_of(&self, id: &str) -> Option<&Act> {
        self.act.filter(|a| a.id == id)
    }
}

/// One of the 20 worlds. Event hooks dispatch on `a.id`.
pub trait World: Send {
    fn id(&self) -> &'static str;
    /// `false` while a world is still a stub; parity skips its scenarios.
    fn ported(&self) -> bool {
        true
    }
    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts);
    /// Starts or polls whatever [`World::draw`] needs from these inputs, without blocking and
    /// without touching events. `false` while `draw` would show a stand-in.
    fn prepare(&mut self, _t: f64, _dt: f64, _o: &WorldOpts) -> bool {
        true
    }
    /// `true` when the world draws all twelve [`Sky`] scenes.
    fn all_skies(&self) -> bool {
        false
    }
    /// Cap (0..1) on the display's brightness floor for the frame just drawn; 0 keeps true black.
    fn floor_cap(&self) -> f64 {
        1.0
    }
    /// REF `EVD[id]`.
    fn events(&self) -> &'static [EvDef] {
        &[]
    }
    /// REF `d.start(e, q, c)`: set `a.dir`/`a.dur`/`a.skip` and `a.ext`; draws only `ev`.
    fn ev_start(&mut self, _a: &mut Act, _q: &EvQ, _ev: &mut dyn Rand) {}
    /// REF `d.draw(e, q, c)`, clipped to x 0..95 by the caller. `a` is mutable (flocks step here).
    fn ev_draw(&mut self, _cv: &mut Canvas, _a: &mut Act, _q: &EvQ, _f: &mut Fx) {}
    /// REF `d.end(e, q, c)` (called after the event is cleared).
    fn ev_end(&mut self, _a: &Act) {}
}

/// Name and description of one world, as listed by the API.
#[derive(Clone, Copy)]
pub struct WorldMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub how: &'static str,
    /// Art style; the 20 worlds drawn in Rust are `"classic"`.
    pub style: &'static str,
}

/// Makes worlds by id, for the future-blend twin and [`WorldState::new`].
pub trait Factory {
    fn make(id: &str) -> Option<Box<dyn World>>;
    /// Stands in for an unknown id.
    fn fallback() -> Box<dyn World>;
}

/// One mounted world: the instance, its future-blend twin, the event scheduler and scratch buffers.
pub struct WorldState<F: Factory> {
    pub world: Box<dyn World>,
    fut: Option<Box<dyn World>>,
    pub ev: Option<EvState>,
    futbuf: Vec<u8>,
    factory: PhantomData<fn() -> F>,
}

impl<F: Factory> WorldState<F> {
    /// Unknown ids fall back to [`Factory::fallback`].
    pub fn new(id: &str) -> Self {
        Self::with(F::make(id).unwrap_or_else(F::fallback))
    }

    pub fn with(world: Box<dyn World>) -> Self {
        WorldState {
            world,
            fut: None,
            ev: None,
            futbuf: vec![0; W * H * 3],
            factory: PhantomData,
        }
    }

    /// The inputs as this world draws them: a twelve-sky world takes `wx` from its sky and has
    /// no +3 h band.
    pub fn opts(&self, o: &WorldOpts) -> WorldOpts {
        let mut o = *o;
        if self.world.all_skies() {
            o.wx = o.sky.wx();
            o.fx = None;
        }
        o
    }

    /// See [`World::floor_cap`].
    pub fn floor_cap(&self) -> f64 {
        self.world.floor_cap().clamp(0.0, 1.0)
    }
}

impl<F: Factory> Default for WorldState<F> {
    fn default() -> Self {
        Self::with(F::fallback())
    }
}

pub fn hsh(n: f64) -> f64 {
    let n = m::sin(n * 127.1 + 311.7) * 43758.5453;
    n - m::floor(n)
}

pub fn wnoise(x: f64, y: f64) -> f64 {
    let xi = m::floor(x);
    let yi = m::floor(y);
    let mut xf = x - xi;
    let mut yf = y - yi;
    xf = xf * xf * (3.0 - 2.0 * xf);
    yf = yf * yf * (3.0 - 2.0 * yf);
    let a = hsh(xi + yi * 57.0);
    let b = hsh(xi + 1.0 + yi * 57.0);
    let c = hsh(xi + (yi + 1.0) * 57.0);
    let d = hsh(xi + 1.0 + (yi + 1.0) * 57.0);
    a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf
}

pub fn wfbm(x: f64, y: f64) -> f64 {
    wnoise(x, y) * 0.55
        + wnoise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3
        + wnoise(x * 4.3 + 9.1, y * 4.3 + 3.7) * 0.15
}

/// REF `worldFrame`: evTick, world draw, +3 h future blend (x 88..W, Bayer dither over 16 px),
/// event draw (clipped to x 0..95), amber LUT. `ev` = crypto stream, `amb` = `Math.random` stream.
#[allow(clippy::too_many_arguments)]
pub fn world_frame<F: Factory>(
    cv: &mut Canvas,
    t: f64,
    dt: f64,
    st: &mut WorldState<F>,
    ctx: &WorldCtx,
    o: &WorldOpts,
    ev: &mut dyn Rand,
    amb: &mut dyn Rand,
) {
    let o = &st.opts(o);
    let q = EvQ::new(o, t, dt, ctx.night_playlist);
    ev_tick(&mut st.ev, &mut *st.world, &q, ctx, dt, ev);
    {
        let act = st.ev.as_ref().and_then(|s| s.act.as_ref());
        let mut f = Fx {
            t,
            dt,
            ev: &mut *ev,
            amb: &mut *amb,
            act,
        };
        st.world.draw(cv, &mut f, o);
    }
    if let Some(fx) = o.fx {
        let id = st.world.id();
        let fut = st.fut.get_or_insert_with(|| F::make(id).expect("world id"));
        let mut o2 = *o;
        o2.wx = fx;
        o2.fx = None;
        if let Some(fw) = o.fwind {
            o2.wind = fw;
        }
        cv.render_to(&mut st.futbuf, |cv| {
            cv.clr();
            cv.set_clip(88.0, 0.0, (W - 88) as f64, H as f64);
            let mut f = Fx {
                t,
                dt,
                ev: &mut *ev,
                amb: &mut *amb,
                act: None,
            };
            fut.draw(cv, &mut f, &o2);
            cv.no_clip();
        });
        for x in 88..W {
            let r = f64::min(1.0, (x - 88) as f64 / 16.0);
            for y in 0..H {
                if bayer(x as i32, y as i32) < r {
                    let i = (y * W + x) * 3;
                    cv.fb[i..i + 3].copy_from_slice(&st.futbuf[i..i + 3]);
                }
            }
        }
    }
    if let Some(a) = st.ev.as_mut().and_then(|s| s.act.as_mut()) {
        cv.set_clip(0.0, 0.0, 95.0, H as f64);
        let mut f = Fx {
            t,
            dt,
            ev: &mut *ev,
            amb: &mut *amb,
            act: None,
        };
        st.world.ev_draw(cv, a, &q, &mut f);
        cv.no_clip();
    }
    if ctx.night_playlist {
        amber_lut(cv);
    }
}

/// REF `amberLut` (Uint8 stores truncate).
pub fn amber_lut(cv: &mut Canvas) {
    let (px, _) = cv.fb.as_chunks_mut::<3>();
    for p in px {
        let mx = f64::max(f64::max(p[0] as f64, p[1] as f64), p[2] as f64) * 0.8;
        p[0] = mx as u8;
        p[1] = (mx * 0.52) as u8;
        p[2] = (mx * 0.08) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Seq;
    use std::sync::{Arc, Mutex};

    type Seen = Arc<Mutex<Vec<(Wx, Sky, Option<Wx>)>>>;

    struct All(Seen);
    struct NoWorlds;
    impl Factory for NoWorlds {
        fn make(_id: &str) -> Option<Box<dyn World>> {
            None
        }
        fn fallback() -> Box<dyn World> {
            Box::new(All(Seen::default()))
        }
    }
    impl World for All {
        fn id(&self) -> &'static str {
            "all"
        }
        fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, o: &WorldOpts) {
            self.0.lock().unwrap().push((o.wx, o.sky, o.fx));
        }
        fn all_skies(&self) -> bool {
            true
        }
        fn floor_cap(&self) -> f64 {
            -1.0
        }
    }

    fn frames(st: &mut WorldState<NoWorlds>, s: &WorldIn) -> Vec<u8> {
        let mut cv = Canvas::new();
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        let ctx = WorldCtx::default();
        for i in 0..3 {
            world_frame(
                &mut cv,
                f64::from(i) * 0.05,
                0.05,
                st,
                &ctx,
                &wnorm(s),
                &mut ev,
                &mut amb,
            );
        }
        cv.fb.to_vec()
    }

    #[test]
    fn twelve_sky_worlds_take_wx_from_the_sky() {
        let seen = Seen::default();
        let mut st = WorldState::<NoWorlds>::with(Box::new(All(seen.clone())));
        let mut run = |s: WorldIn| {
            seen.lock().unwrap().clear();
            frames(&mut st, &s);
            let v = seen.lock().unwrap();
            assert_eq!(v.len(), 3, "one draw per frame: no +3 h band");
            v[2]
        };
        let got = run(WorldIn {
            wx: Some(Wx::Cloudy),
            sky: Some(Sky::Partly),
            future: Some(Wx::Rain),
            ..WorldIn::default()
        });
        assert_eq!(got, (Wx::Clear, Sky::Partly, None));
        // Missing sky is filled from wx and wind.
        let got = run(WorldIn {
            wx: Some(Wx::Clear),
            wind: Some(25.0),
            ..WorldIn::default()
        });
        assert_eq!(got, (Wx::Clear, Sky::Windy, None));
        // A hail shower during a storm draws as rain.
        let got = run(WorldIn {
            wx: Some(Wx::Storm),
            sky: Some(Sky::Hail),
            ..WorldIn::default()
        });
        assert_eq!(got, (Wx::Rain, Sky::Hail, None));
        assert!(st.fut.is_none());
        assert_eq!(st.floor_cap(), 0.0);
    }
}
