//! Scenes: the `Scene` trait, the registry and the shared frame pipeline.

pub mod almanac;
pub mod fonts;
pub mod night;
pub mod washer;
pub mod washer_programs;
pub mod weather;

use super::gfx::canvas::{strip_color, Canvas};
use super::gfx::color::{finish_frame, floor_pass, p, FloorMemo, Rgb};
use super::rng::Rand;

/// Per-frame inputs shared by all scenes.
pub struct FrameCtx<'a> {
    pub t: f64,
    pub dt: f64,
    /// REF `c.s.synced === false` draws the sync dot.
    pub synced: bool,
    /// Crypto-style stream (`Rand::u`).
    pub ev: &'a mut dyn Rand,
    /// `Math.random`-style stream (`Rand::frac`).
    pub amb: &'a mut dyn Rand,
}

/// REF scene flags (`bright`, `lint`, `nofloor`).
#[derive(Clone, Copy, Debug)]
pub struct SceneFlags {
    pub bright: f64,
    pub lint: u32,
    pub nofloor: bool,
}

impl Default for SceneFlags {
    fn default() -> Self {
        SceneFlags {
            bright: 1.0,
            lint: 0x30,
            nofloor: false,
        }
    }
}

pub trait Scene {
    fn id(&self) -> &'static str;
    fn flags(&self) -> SceneFlags;
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx);
    /// Ambient strip (46 cells), sampled after lint and floor.
    fn strip(&self, cv: &Canvas) -> Vec<Rgb>;
}

/// Scene constructor input.
pub enum SceneInput {
    None,
    Weather(weather::WeatherCtx),
    Night(night::NightClock),
    Washer(washer::WasherView),
    Almanac(almanac::AlmanacView),
}

/// Registry ids.
pub const IDS: &[&str] = &["fonts", "night", "weather", "washer", "almanac"];

struct FontsScene;

impl Scene for FontsScene {
    fn id(&self) -> &'static str {
        "fonts"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        fonts::render(cv, c.t);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_color(p::ACCENT, 0.3)
    }
}

struct NightScene {
    clock: night::NightClock,
}

impl Scene for NightScene {
    fn id(&self) -> &'static str {
        "night"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            bright: night::BRIGHT,
            lint: night::LINT,
            nofloor: night::NOFLOOR,
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        night::render(cv, c.t, &self.clock);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_color(p::VOID, 0.0)
    }
}

struct WasherScene {
    view: washer::WasherView,
    t: f64,
}

impl Scene for WasherScene {
    fn id(&self) -> &'static str {
        "washer"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: washer::LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        washer::render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        washer::strip(self.t, &self.view)
    }
}

/// Builds a scene by id; `None` for unknown ids or mismatched input.
pub fn make(id: &str, input: SceneInput) -> Option<Box<dyn Scene>> {
    match (id, input) {
        ("fonts", SceneInput::None) => Some(Box::new(FontsScene)),
        ("night", SceneInput::Night(n)) => Some(Box::new(NightScene { clock: n })),
        ("weather", SceneInput::Weather(w)) => Some(Box::new(weather::Weather::new(w))),
        ("world", SceneInput::Weather(w)) => Some(Box::new(weather::WorldScene::new(w))),
        ("washer", SceneInput::Washer(v)) => Some(Box::new(WasherScene { view: v, t: 0.0 })),
        ("almanac", SceneInput::Almanac(v)) => Some(Box::new(almanac::Almanac::new(v))),
        _ => None,
    }
}

/// REF `renderFrame`: clear, draw, sync dot, lint, floor. Returns the strip. `bright` is applied by the caller.
pub fn render_frame(
    sc: &mut dyn Scene,
    cv: &mut Canvas,
    c: &mut FrameCtx,
    floor: f64,
    memo: &mut FloorMemo,
) -> Vec<Rgb> {
    cv.clr();
    cv.no_clip();
    sc.draw(cv, c);
    cv.no_clip();
    if !c.synced {
        cv.rect(1.0, 1.0, 2, 2, super::gfx::color::hex("#8a5a00"), 1.0);
    }
    let f = sc.flags();
    finish_frame(&mut cv.fb, f.lint);
    floor_pass(&mut cv.fb, floor, f.nofloor, memo);
    sc.strip(cv)
}
