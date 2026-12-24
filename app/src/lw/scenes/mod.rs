//! Scenes: the `Scene` trait, the registry and the shared frame pipeline.

pub mod air;
pub mod alert;
pub mod almanac;
pub mod banner;
pub mod calendar;
pub mod digest;
pub mod dryer;
pub mod energy;
pub mod fonts;
pub mod gallery;
pub mod night;
pub mod nowplaying;
pub mod printer;
pub mod ride;
pub mod vacuum;
pub mod washer;
pub mod washer_programs;
pub mod weather;

use super::gfx::canvas::{strip_color, Canvas};
use super::gfx::color::{finish_frame, floor_pass, p, tone_pass, FloorMemo, PhotoTone, Rgb};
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
    /// Photo scene: no lint, no floor, no chroma boost; the photo tone curve instead.
    pub photo: bool,
    /// Rows the ambient strip is sampled from (inclusive); `None` for data-driven strips.
    pub strip_rows: Option<(usize, usize)>,
}

impl Default for SceneFlags {
    fn default() -> Self {
        SceneFlags {
            bright: 1.0,
            lint: 0x30,
            nofloor: false,
            photo: false,
            strip_rows: None,
        }
    }
}

pub trait Scene {
    fn id(&self) -> &'static str;
    fn flags(&self) -> SceneFlags;
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx);
    /// Cap on the brightness floor for the frame just drawn (see `World::floor_cap`).
    fn floor_cap(&self) -> f64 {
        1.0
    }
    /// Ambient strip (46 cells), sampled after lint and floor.
    fn strip(&self, cv: &Canvas) -> Vec<Rgb>;
    /// Palette the sampled ambient strip snaps to (see `SceneFlags::strip_rows`).
    fn strip_palette(&self) -> Option<&[Rgb]> {
        None
    }
}

/// Scene constructor input.
pub enum SceneInput {
    None,
    Weather(weather::WeatherCtx),
    Night(night::NightClock),
    Washer(washer::WasherView),
    Almanac(almanac::AlmanacView),
    Dryer(dryer::DryerView),
    Calendar(calendar::CalendarView),
    Air(air::AirView),
    Energy(energy::EnergyView),
    Banner(banner::BannerView),
    Alert(alert::AlertView),
    Digest(digest::DigestView),
    NowPlaying(nowplaying::NowPlayingView),
    Gallery(gallery::GalleryView),
    Printer(printer::PrinterView),
    Vacuum(vacuum::VacuumView),
    Ride(ride::RideView),
    RideSummary(ride::RideSumView),
}

/// Registry ids.
pub const IDS: &[&str] = &[
    "fonts",
    "night",
    "weather",
    "washer",
    "almanac",
    "dryer",
    "calendar",
    "air",
    "energy",
    "banner",
    "alert",
    "digest",
    "nowplaying",
    "gallery",
    "printer",
    "vacuum",
    "ride",
    "ridesum",
];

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
            photo: false,
            strip_rows: None,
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
        ("dryer", SceneInput::Dryer(v)) => Some(Box::new(dryer::DryerScene::new(v))),
        ("calendar", SceneInput::Calendar(v)) => Some(Box::new(calendar::CalendarScene::new(v))),
        ("air", SceneInput::Air(v)) => Some(Box::new(air::AirScene::new(v))),
        ("energy", SceneInput::Energy(v)) => Some(Box::new(energy::EnergyScene::new(v))),
        ("banner", SceneInput::Banner(v)) => Some(Box::new(banner::BannerScene::new(v))),
        ("alert", SceneInput::Alert(v)) => Some(Box::new(alert::AlertScene::new(v))),
        ("digest", SceneInput::Digest(v)) => Some(Box::new(digest::DigestScene::new(v))),
        ("gallery", SceneInput::Gallery(v)) => Some(Box::new(gallery::GalleryScene::new(v))),
        ("printer", SceneInput::Printer(v)) => Some(Box::new(printer::PrinterScene::new(v))),
        ("vacuum", SceneInput::Vacuum(v)) => Some(Box::new(vacuum::VacuumScene::new(v))),
        ("ride", SceneInput::Ride(v)) => Some(Box::new(ride::RideScene::new(v))),
        ("ridesum", SceneInput::RideSummary(v)) => Some(Box::new(ride::RideSumScene::new(v))),
        ("nowplaying", SceneInput::NowPlaying(v)) => {
            Some(Box::new(nowplaying::NowPlayingScene::new(v)))
        }
        _ => None,
    }
}

/// REF `renderFrame`: clear, draw, sync dot, lint, floor. Returns the strip. `bright` is applied by the caller.
pub fn render_frame(
    sc: &mut dyn Scene,
    cv: &mut Canvas,
    c: &mut FrameCtx,
    floor: f64,
    boost: f64,
    spread: f64,
    memo: &mut FloorMemo,
) -> Vec<Rgb> {
    render_frame_tone(
        sc,
        cv,
        c,
        (floor, boost, spread),
        PhotoTone::default(),
        memo,
    )
}

/// `render_frame` with the tone a photo scene gets instead of lint and floor.
pub fn render_frame_tone(
    sc: &mut dyn Scene,
    cv: &mut Canvas,
    c: &mut FrameCtx,
    (floor, boost, spread): (f64, f64, f64),
    tone: PhotoTone,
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
    if f.photo {
        tone_pass(&mut cv.fb, tone, memo);
    } else {
        finish_frame(&mut cv.fb, f.lint);
        let floor = floor.min(sc.floor_cap());
        floor_pass(&mut cv.fb, floor, boost, spread, f.nofloor, memo);
    }
    sc.strip(cv)
}

#[cfg(test)]
mod floor_cap_tests {
    use super::*;

    struct Capped(f64);
    impl Scene for Capped {
        fn id(&self) -> &'static str {
            "capped"
        }
        fn flags(&self) -> SceneFlags {
            SceneFlags::default()
        }
        fn draw(&mut self, cv: &mut Canvas, _c: &mut FrameCtx) {
            cv.px(1.0, 0.0, [60; 3], 1.0);
        }
        fn floor_cap(&self) -> f64 {
            self.0
        }
        fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
            Vec::new()
        }
    }

    #[test]
    fn floor_cap_zero_keeps_black_and_dark_pixels() {
        let frame = |cap: f64| {
            let (mut ev, mut amb) = (crate::lw::rng::Seq::new(1), crate::lw::rng::Seq::new(2));
            let mut c = FrameCtx {
                t: 0.0,
                dt: 0.05,
                ev: &mut ev,
                amb: &mut amb,
                synced: true,
            };
            let mut cv = Canvas::new();
            let mut memo = FloorMemo::new();
            render_frame(&mut Capped(cap), &mut cv, &mut c, 0.5, 1.0, 0.0, &mut memo);
            (cv.getpx(0.0, 0.0), cv.getpx(1.0, 0.0))
        };
        assert_eq!(frame(0.0), ([0; 3], [60; 3]));
        let (black, dark) = frame(1.0);
        assert_eq!(black, [0; 3]);
        assert!(dark[0] > 60, "the floor lifts it without the cap");
    }
}
