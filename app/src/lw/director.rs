//! Director: chooses scenes, owns render state, applies night scale and control requests.

use super::data::{days_from_civil, now_caption};
use super::ephem;
use super::gfx::canvas::{Canvas, W};
use super::gfx::color::{p, FloorMemo, Rgb};
use super::gfx::color::{Faith, PhotoTone};
use super::gfx::font::{ClockCfg, Colon};
use super::image::Slot;
use super::m;
use super::rng::OsPool;
use super::rotation::{Dir, Rotation};
use super::scenes::almanac::AlmanacView;
use super::scenes::banner::{self, BannerView};
use super::scenes::calendar::CalendarView;
use super::scenes::digest::DigestView;
use super::scenes::dryer::DryerView;
use super::scenes::gallery::GalleryView;
use super::scenes::night::NightClock;
use super::scenes::nowplaying::NowPlayingView;
use super::scenes::printer::PrinterView;
use super::scenes::vacuum::VacuumView;
use super::scenes::weather::{Weather, WeatherCtx};
use super::scenes::{self, render_frame_tone, FrameCtx, Scene, SceneInput};
use super::scenes::{air::AirView, energy::EnergyView};
use super::sched::{self, P1Kind, Plan, Sched};
use super::sky::HailShower;
use super::world::{world_events, Sky, Tod, WorldIn, WORLD_IDS};
use super::MotionHint;
use super::{testcards, LwControl, LwInputs, LwMode, LwOut, LwPlaylist, LwStatus, Wall};
use crate::models::{LwClock, LwColon, LwRotation};
use crate::render::{Frame, STRIP_LEDS};
use std::time::{Duration, Instant};

/// Minimum time between real renders (about 30 fps); frames in between reuse the last one.
const MIN_FRAME: Duration = Duration::from_millis(33);
const MAX_DT: f64 = 0.1;
const DISSOLVE_S: f64 = 0.5;
const NIGHT_FADE_S: f64 = 3.0;
const RING: usize = 600;

#[derive(Clone, PartialEq, Eq, Debug)]
enum Sel {
    Weather,
    Almanac,
    Night,
    Fonts,
    Card(String),
    /// Washer, dryer, calendar, air, energy, digest, nowplaying, gallery, printer, vacuum, ride or ridesum, built from the pushed data.
    Data(&'static str),
    /// P0 takeover (the number counts takeovers).
    Alert(u64),
}

/// Scenes built from pushed data (`show` and the loops).
const DATA_SCENES: [&str; 12] = [
    "washer",
    "dryer",
    "calendar",
    "air",
    "energy",
    "digest",
    "nowplaying",
    "gallery",
    "printer",
    "vacuum",
    "ride",
    "ridesum",
];

impl Sel {
    fn id(&self) -> &str {
        match self {
            Sel::Weather => "weather",
            Sel::Almanac => "almanac",
            Sel::Night => "night",
            Sel::Fonts => "fonts",
            Sel::Card(c) => c,
            Sel::Data(id) => id,
            Sel::Alert(_) => "alert",
        }
    }
    fn from_id(id: &str) -> Option<Sel> {
        if let Some(d) = DATA_SCENES.iter().find(|d| **d == id) {
            return Some(Sel::Data(d));
        }
        match id {
            "weather" => Some(Sel::Weather),
            "almanac" => Some(Sel::Almanac),
            "night" => Some(Sel::Night),
            "fonts" => Some(Sel::Fonts),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dissolve,
    Fade,
}

struct Trans {
    kind: Kind,
    start: f64,
    dur: f64,
    from_scale: f64,
    prev: Vec<u8>,
}

/// A scene built from pushed data. It is rebuilt only when the data it shows changes
/// (`fp`), never on an unrelated PATCH, and keeps its start time `t0` across rebuilds.
struct DataScene {
    id: &'static str,
    rev: u64,
    /// Image store version the scene was checked at.
    img: u64,
    /// Local-minute stamp the fingerprint was taken at.
    min: i64,
    fp: u64,
    t0: f64,
    scene: Box<dyn Scene>,
}

struct Cache {
    at: Instant,
    rev: u64,
    mode: LwMode,
    out: LwOut,
    px: Vec<[u8; 3]>,
}

pub struct Director {
    ev: OsPool,
    amb: OsPool,
    cv: Canvas,
    memo: FloorMemo,
    lux_smooth: LuxSmooth,
    weather: Weather,
    hail: HailShower,
    alm: Option<(u64, Box<dyn Scene>)>,
    alm_supported: bool,
    /// Scene clock, advanced by clamped real dt.
    t: f64,
    last_now: Option<Instant>,
    sel: Option<Sel>,
    sel_t0: f64,
    /// Gallery revision whose resolve-in has played.
    gal_rev: std::sync::atomic::AtomicU64,
    sched: Sched,
    /// Data-built scene on screen.
    data_scene: Option<DataScene>,
    /// P0 takeover scene: (takeover number, start time, scene).
    tk_scene: Option<(u64, f64, Box<dyn Scene>)>,
    /// P1 banner: (banner number, start time).
    ban: Option<(u64, f64)>,
    /// The banner is sliding in or out.
    sliding: bool,
    seq_seen: Option<u64>,
    /// Set on the first frame: the control pending then is the baseline and is not replayed.
    primed: bool,
    over: Option<(Sel, Instant)>,
    trans: Option<Trans>,
    last_fb: Vec<u8>,
    /// Sampling rows of the scene drawn this frame, if its strip is a plain copy of the display.
    strip_rows: Option<(usize, usize)>,
    /// Palette the sampled strip snaps to; rebuilt only when the scene's palette changes.
    strip_palette: Option<std::sync::Arc<[Rgb]>>,
    tmp: Vec<u8>,
    cache: Option<Cache>,
    ring: Vec<u32>,
    ring_pos: usize,
    status: LwStatus,
    /// What the status says is showing changed since `take_moved`.
    moved: bool,
    rot: Rotation,
    rot_cfg: Option<LwRotation>,
    /// World chosen by the rotation (kept between boundaries).
    rot_world: &'static str,
    /// World mounted in the weather scene.
    world: &'static str,
    /// `Show { world }` for the length of the hold.
    over_world: Option<&'static str>,
    /// `Show { sky, tod }` for the length of the hold.
    over_look: (Option<Sky>, Option<Tod>),
    /// A Home loop began (or the rotation settings changed) and no pick was made yet.
    new_loop: bool,
    /// The panel is held by a manual world change outside the loop; a pause keeps it up.
    over_step: bool,
    /// A loop began while a `show` or test card held the panel.
    loop_owed: bool,
    seen_rev: Option<u64>,
    force: Option<&'static str>,
    trig_n: Option<u64>,
    /// Scene time spent off the weather scene, handed to its scheduler as a pause.
    away: f64,
}

pub(super) fn clock_cfg(c: &LwClock) -> ClockCfg {
    ClockCfg {
        h12: c.h12,
        seconds: c.seconds,
        lead0: c.lead0,
        colon: match c.colon {
            LwColon::Steady => Colon::Steady,
            LwColon::Blink => Colon::Blink,
        },
    }
}

/// Settings site, else the one pushed by Home Assistant.
fn site_of(inp: &LwInputs, now: Instant) -> Option<crate::models::LwSite> {
    inp.settings.site.or_else(|| inp.data.site(now))
}

fn static_world(id: &str) -> Option<&'static str> {
    WORLD_IDS.iter().copied().find(|w| *w == id)
}

/// Seconds east of UTC implied by the local clock fields vs `utc_s` (rounded to a minute).
fn tz_offset_s(wall: &Wall) -> i64 {
    let l = wall.local;
    let days = days_from_civil(i64::from(l.year), i64::from(l.month), i64::from(l.day));
    let local =
        days * 86_400 + i64::from(l.hour) * 3600 + i64::from(l.minute) * 60 + i64::from(l.second);
    let d = local - m::floor(wall.utc_s) as i64;
    (d + 30).div_euclid(60) * 60
}

/// Time of day without a site: local hour heuristic (day 07-18, dusk 06-07 and 18-20, else night).
fn tod_from_hour(h: u8) -> Tod {
    match h {
        7..=17 => Tod::Day,
        6 | 18 | 19 => Tod::Dusk,
        _ => Tod::Night,
    }
}

/// Builds the scene inputs from settings, pushed data and the wall clock.
/// Time of day from the sun at the site, else from the local hour.
fn tod_of(inp: &LwInputs, wall: &Wall, now: Instant) -> Tod {
    site_of(inp, now).map_or_else(
        || tod_from_hour(wall.local.hour),
        |s| ephem::tod_from_el(ephem::sun_el(wall.utc_s, s.lat, s.lon)),
    )
}

fn lux_weight(lux: f64, low: f64, high: f64) -> f64 {
    if lux.is_nan() || lux <= 0.0 {
        return 0.0;
    }
    ((lux.ln() - low.ln()) / (high.ln() - low.ln())).clamp(0.0, 1.0)
}

/// Time-of-day floor weight: night 0, dusk 0.5, day 1.
fn tod_weight(tod: Tod) -> f64 {
    match tod {
        Tod::Night => 0.0,
        Tod::Dusk => 0.5,
        Tod::Day => 1.0,
    }
}

/// Time constant of the adaptive-floor smoothing, seconds.
const LUX_TAU_S: f64 = 120.0;

/// Smoothed adaptive-floor weight. Inactive (`None`) unless adaptive is on and lux is fresh.
/// A render gap longer than this restarts the smoothing at the target.
const LUX_GAP_S: f64 = 30.0;

#[derive(Default)]
struct LuxSmooth {
    ws: Option<f64>,
    last: Option<Instant>,
}

impl LuxSmooth {
    /// Advance to `now` and return the weight to use, or `None` for time-of-day behaviour.
    fn step(
        &mut self,
        f: &crate::models::LwFloor,
        lux: Option<f64>,
        tod: Tod,
        now: Instant,
    ) -> Option<f64> {
        let Some(l) = lux.filter(|_| f.adaptive) else {
            self.ws = None;
            self.last = None;
            return None;
        };
        let w = lux_weight(l, f.lux_low, f.lux_high);
        let ws = match (self.ws, self.last) {
            (Some(ws), Some(t)) => {
                let gap = now.saturating_duration_since(t).as_secs_f64();
                if gap > LUX_GAP_S {
                    // Not rendered for a while (panel off): nothing on screen to keep
                    // continuous, so start at the current target.
                    w
                } else {
                    let dt = gap.clamp(0.0, 5.0);
                    ws + (w - ws) * (1.0 - (-dt / LUX_TAU_S).exp())
                }
            }
            _ => tod_weight(tod),
        };
        self.ws = Some(ws);
        self.last = Some(now);
        Some(ws)
    }
}

/// Floor (L, chroma boost, spread) for this frame: the day values by day, the night values
/// (boost 1.0) by night, halfway at dusk. The Night scene uses the night values.
/// With `adaptive_w` (the smoothed log-lux weight, see `LuxSmooth`) the weight replaces the
/// time of day.
fn floor_params(
    f: &crate::models::LwFloor,
    tod: Tod,
    night_scene: bool,
    adaptive_w: Option<f64>,
) -> (f64, f64, f64) {
    let w = day_weight(tod, night_scene, adaptive_w);
    let mix = |n: f64, d: f64| n + (d - n) * w;
    (mix(f.night, f.day), mix(1.0, f.chroma_boost), f.spread)
}

/// Day weight (0 night, 1 day): the smoothed lux weight when adaptive, else the time of day.
fn day_weight(tod: Tod, night_scene: bool, adaptive_w: Option<f64>) -> f64 {
    match (night_scene, tod) {
        (true, _) => 0.0,
        _ => adaptive_w.unwrap_or_else(|| tod_weight(tod)),
    }
}

/// Photo tone for this frame: the gallery floor follows the same day weight as the main floor.
fn photo_tone(g: &crate::models::LwGallery, w: f64) -> PhotoTone {
    PhotoTone {
        f: g.floor_night + (g.floor_day - g.floor_night) * w,
        gamma: g.shadow_gamma,
        sat: g.saturation,
        faith: (g.style == crate::models::LwStyle::Faithful).then_some(Faith {
            map: g.tone_map,
            black_l: g.display_black_l,
            reflect: g.reflectance,
            peak: g.peak,
            amb: w,
        }),
    }
}

fn scene_inputs(
    inp: &LwInputs,
    wall: &Wall,
    now: Instant,
) -> (WeatherCtx, Option<AlmanacView>, NightClock) {
    let cfg = clock_cfg(&inp.settings.clock);
    let site = site_of(inp, now);
    let tod = tod_of(inp, wall, now);
    let unit = inp.settings.temp_unit.resolve(inp.data.units(now));
    let ov = inp.data.overlay(now, wall.utc_s, unit, wall.local);
    let hi = ov.hi_lo.map(|h| h.0);
    let weather = WeatherCtx {
        world: inp.data.world_in(now, wall.utc_s, tod),
        clock: cfg,
        ov: Some(ov),
        ..WeatherCtx::default()
    };
    let almanac = site.map(|s| {
        AlmanacView::compute(
            wall.utc_s,
            tz_offset_s(wall),
            s.lat,
            s.lon,
            inp.settings.clock.h12,
        )
    });
    let l = wall.local;
    let night = NightClock {
        hh: i32::from(l.hour),
        mm: i32::from(l.minute),
        ss: i32::from(l.second),
        cfg,
        hi,
        moon_phase: ephem::moon(wall.utc_s).phase,
    };
    (weather, almanac, night)
}

/// Applies a preview's weather and time of day to what is drawn: the world and the caption.
fn preview(ctx: &mut WeatherCtx, (sky, tod): (Option<Sky>, Option<Tod>)) {
    let w = &mut ctx.world;
    if let Some(t) = tod {
        w.tod = Some(t);
        w.lights = None;
    }
    let Some(s) = sky else {
        return;
    };
    w.sky = Some(s);
    w.wx = Some(s.wx());
    // The worlds that draw five states only tell windy and fog apart by these.
    w.wind = Some(match s {
        Sky::Windy => 28.0,
        Sky::Lightning | Sky::Storm => 30.0,
        _ => 7.0,
    });
    w.haze = (s == Sky::Fog).then_some(0.8);
    w.future = None;
    w.future_wind = None;
    if let Some(ov) = &mut ctx.ov {
        ov.caption = now_caption(s).into();
        ov.future = false;
    }
}

fn hhmm(s: &str) -> Option<u32> {
    let (h, m) = s.split_once(':')?;
    Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
}

pub(super) fn in_night_window(inp: &LwInputs, wall: &Wall) -> bool {
    if !inp.settings.night.enabled {
        return false;
    }
    let now = u32::from(wall.local.hour) * 60 + u32::from(wall.local.minute);
    let (Some(s), Some(e)) = (
        hhmm(&inp.settings.night.start),
        hhmm(&inp.settings.night.end),
    ) else {
        return false;
    };
    if s <= e {
        now >= s && now < e
    } else {
        now >= s || now < e
    }
}

fn playlist_name(p: LwPlaylist) -> &'static str {
    match p {
        LwPlaylist::Auto => "lw-auto",
        LwPlaylist::Home => "lw-home",
        LwPlaylist::Night => "lw-night",
        LwPlaylist::Laundry => "lw-laundry",
        LwPlaylist::Ride => "lw-ride",
    }
}

fn lerp_bytes(out: &mut [u8], a: &[u8], b: &[u8], p: f64) {
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = (f64::from(*x) + (f64::from(*y) - f64::from(*x)) * p + 0.5) as u8;
    }
}

impl Director {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Director {
            ev: OsPool::new(),
            amb: OsPool::new(),
            cv: Canvas::new(),
            memo: FloorMemo::new(),
            lux_smooth: LuxSmooth::default(),
            weather: Weather::new(WeatherCtx {
                world_id: "skyline",
                ..WeatherCtx::default()
            }),
            hail: HailShower::default(),
            alm: None,
            alm_supported: scenes::make("almanac", SceneInput::Almanac(AlmanacView::reference()))
                .is_some(),
            t: 0.0,
            last_now: None,
            sel: None,
            sel_t0: 0.0,
            gal_rev: std::sync::atomic::AtomicU64::new(0),
            sched: Sched::new(),
            data_scene: None,
            tk_scene: None,
            ban: None,
            sliding: false,
            seq_seen: None,
            primed: false,
            over: None,
            trans: None,
            last_fb: Vec::new(),
            strip_rows: None,
            strip_palette: None,
            tmp: Vec::new(),
            cache: None,
            ring: Vec::with_capacity(RING),
            ring_pos: 0,
            status: LwStatus::default(),
            moved: false,
            rot: Rotation::new(),
            rot_cfg: None,
            rot_world: "skyline",
            world: "skyline",
            over_world: None,
            over_look: (None, None),
            new_loop: false,
            over_step: false,
            loop_owed: false,
            seen_rev: None,
            force: None,
            trig_n: None,
            away: 0.0,
        }
    }

    /// Latest status; render-time percentiles cover the last 600 real renders.
    pub fn status(&self) -> LwStatus {
        let mut s = self.status.clone();
        if !self.ring.is_empty() {
            let mut v = self.ring.clone();
            v.sort_unstable();
            s.render_us_p50 = v[v.len() / 2];
            s.render_us_p99 = v[(v.len() * 99 / 100).min(v.len() - 1)];
        }
        s
    }

    /// True once after the scene, world or loop position changes, so `POST /display/step` (which
    /// reads the published status) does not decide on a second-old one.
    pub fn take_moved(&mut self) -> bool {
        std::mem::take(&mut self.moved)
    }

    fn apply_control(&mut self, inp: &LwInputs, now: Instant, wall: &Wall, alm_ok: bool) -> bool {
        if !self.primed {
            // A request left over from before this Director existed is not replayed, except a
            // `show` still holding the panel: it is what brought Living Window up. One that
            // arrives after the first frame is.
            self.primed = true;
            let holding = inp.show_until.is_some_and(|u| now < u)
                && matches!(inp.control, Some((_, LwControl::Show { .. })));
            if !holding {
                self.seq_seen = inp.control.as_ref().map(|c| c.0);
                return false;
            }
        }
        let Some((seq, ctl)) = &inp.control else {
            return false;
        };
        if self.seq_seen == Some(*seq) {
            return false;
        }
        self.seq_seen = Some(*seq);
        match ctl {
            LwControl::NextScene => {
                self.end_step_hold();
                self.sched.next();
            }
            LwControl::PrevScene => {
                self.end_step_hold();
                self.sched.prev();
            }
            LwControl::NextWorld | LwControl::PrevWorld => {
                let dir = if *ctl == LwControl::NextWorld {
                    Dir::Next
                } else {
                    Dir::Prev
                };
                self.step_world(dir, inp, now, wall);
            }
            LwControl::Show {
                scene,
                hold_s,
                world,
                sky,
                tod,
            } => {
                let avail = |s: &Sel| match s {
                    Sel::Almanac => alm_ok,
                    Sel::Data(id) => self.sched.available(id, now, wall, inp),
                    _ => true,
                };
                if let Some(s) = Sel::from_id(scene).filter(avail) {
                    self.over_world = world
                        .as_deref()
                        .filter(|_| s == Sel::Weather)
                        .and_then(static_world);
                    self.over_look = if s == Sel::Weather {
                        (*sky, *tod)
                    } else {
                        (None, None)
                    };
                    let until = now + Duration::from_secs(u64::from(*hold_s));
                    // replayed on a first frame, it still ends with the hold it started
                    let until = inp.show_until.map_or(until, |u| u.min(until));
                    self.over = Some((s, until));
                    self.over_step = false;
                }
            }
            LwControl::Release => {
                self.over = None;
                self.over_world = None;
                self.over_look = (None, None);
            }
            LwControl::TriggerEvent { id } => {
                match world_events(self.world).into_iter().find(|e| e == id) {
                    Some(e) => {
                        self.force = Some(e);
                        self.weather.rearm_force();
                    }
                    None => self.trig_n = Some(self.trig_n.map_or(1, |n| n + 1)),
                }
            }
            // Test cards arrive through `LwMode::TestCard`.
            LwControl::TestCard { .. } => {}
        }
        true
    }

    /// A manual world change (`rotation::Rotation::step`). The stepped world gets the full Weather
    /// duration, and comes up if something else shows. In a Weather turn of several worlds it takes
    /// the place of the showing one: as many follow as would have.
    fn step_world(&mut self, dir: Dir, inp: &LwInputs, now: Instant, wall: &Wall) {
        let l = wall.local;
        let lat = site_of(inp, now).map(|s| s.lat);
        let date = (l.year, l.month, l.day);
        let cfg = &inp.settings.rotation;
        let Some(w) = self
            .rot
            .step(cfg, dir, date, lat, self.rot_world, &mut self.amb)
        else {
            return;
        };
        self.rot_world = static_world(&w).unwrap_or("skyline");
        // This is the loop's world: a pick still owed would replace it.
        (self.new_loop, self.loop_owed) = (false, false);
        self.over_world = None;
        self.over_look = (None, None);
        if self.over.as_ref().is_some_and(|o| o.0 != Sel::Weather) {
            self.over = None;
        }
        // Night, a ride: no loop to move, so the world is held for Weather's usual turn.
        let hold = || {
            let secs = inp
                .settings
                .home_loop
                .iter()
                .find(|e| e.scene == "weather")
                .map_or(20, |e| e.duration_s);
            (Sel::Weather, now + Duration::from_secs(secs.into()))
        };
        if self.over.is_some() {
            if self.over_step {
                self.over = Some(hold());
            }
        } else if self.sched.looping() {
            if self.sel != Some(Sel::Weather) {
                self.sched.goto_weather();
            }
            self.sched.restart();
        } else {
            self.over = Some(hold());
            self.over_step = true;
        }
    }

    /// A scene step leaves a world held outside the loop.
    fn end_step_hold(&mut self) {
        if std::mem::take(&mut self.over_step) {
            self.over = None;
        }
    }

    fn choose(&mut self, now: Instant, mode: &LwMode, plan: &Plan) -> Sel {
        // A P0 takeover wins over a test card.
        if plan.takeover.is_some() {
            return Sel::Alert(plan.takeover_gen);
        }
        if let LwMode::TestCard { id, until } = mode {
            if now < *until && testcards::is_card(id) {
                self.sched.reset_loop();
                return Sel::Card(id.clone());
            }
        }
        if let Some((s, until)) = &self.over {
            if now < *until {
                self.sched.reset_loop();
                return s.clone();
            }
            self.over = None;
            self.over_world = None;
            self.over_look = (None, None);
        }
        Sel::from_id(plan.base.scene).unwrap_or(Sel::Weather)
    }

    pub fn render(
        &mut self,
        now: Instant,
        wall: Wall,
        inputs: &LwInputs,
        mode: &LwMode,
        out: &mut Frame,
    ) -> LwOut {
        let (mut wctx, aview, nclock) = scene_inputs(inputs, &wall, now);
        let alm_ok = self.alm_supported && aview.is_some();
        let ctl = self.apply_control(inputs, now, &wall, alm_ok);
        if let Some(c) = &self.cache {
            let fresh = now.saturating_duration_since(c.at) < MIN_FRAME;
            if fresh && !ctl && c.rev == inputs.rev && c.mode == *mode {
                for (d, s) in out.px.iter_mut().zip(&c.px) {
                    *d = *s;
                }
                return c.out.clone();
            }
        }
        let t_real = Instant::now();
        let dt = self
            .last_now
            .map_or(0.033, |p| now.saturating_duration_since(p).as_secs_f64())
            .clamp(0.0, MAX_DT);
        if inputs.paused {
            // A user pause holds the scene on screen: its dwell does not run.
            let gap = self
                .last_now
                .map_or(Duration::ZERO, |p| now.saturating_duration_since(p));
            self.sched.hold(gap);
            if let Some((_, until)) = self.over.as_mut().filter(|_| self.over_step) {
                *until += gap;
            }
        }
        self.last_now = Some(now);
        self.t += dt;
        let storm = wctx.world.sky == Some(Sky::Storm);
        if self.hail.step(dt, storm, inputs.paused, &mut self.ev) {
            wctx.world.sky = Some(Sky::Hail);
        }
        if self.seen_rev != Some(inputs.rev) {
            self.seen_rev = Some(inputs.rev);
            // How many worlds a turn shows is not a reason to draw again.
            let cfg = LwRotation {
                worlds_in_a_row: 1,
                ..inputs.settings.rotation.clone()
            };
            if self.rot_cfg.as_ref() != Some(&cfg) {
                self.rot_cfg = Some(cfg);
                self.rot.clear_forward();
                self.new_loop = true;
            }
        }
        self.sched.alm_ok = alm_ok;
        self.sched.t = self.t;
        self.sched.held = match &self.over {
            Some((s, until)) if now < *until => Some(*s == Sel::Data("gallery")),
            _ => matches!(mode, LwMode::TestCard { until, .. } if now < *until).then_some(false),
        };
        let plan = self.sched.tick(now, &wall, inputs, mode);
        // A loop boundary in the same tick picks its own world.
        if plan.world_next && !plan.loop_start {
            if let Some(w) = self.rot.advance(&inputs.settings.rotation, &mut self.amb) {
                self.rot_world = static_world(&w).unwrap_or("skyline");
            }
        }
        let mut sel = self.choose(now, mode, &plan);
        // A `show` or test card restarts the loop every frame; the world is picked when it ends.
        self.loop_owed |= plan.loop_start;
        let held = self.over.is_some() || matches!(sel, Sel::Card(_));
        if !held && std::mem::take(&mut self.loop_owed) {
            self.new_loop = true;
        }
        if sel == Sel::Weather {
            preview(&mut wctx, self.over_look);
        }
        self.update_world(&sel, inputs, &wall, now);
        sel = self.hand_over(sel, &wctx.world, dt);
        if self.sel.as_ref() != Some(&sel) {
            self.switch(&sel);
        }
        let (strip, scale) = self.draw(&sel, dt, inputs, (&wall, now), &plan, wctx, aview, nclock);
        let scale = self.blend(scale);
        self.last_fb.clone_from(&self.cv.fb);
        for (d, s) in out.px.iter_mut().zip(self.cv.fb.as_chunks::<3>().0) {
            *d = *s;
        }
        let mut cells = [[0u8; 3]; STRIP_LEDS];
        for (d, s) in cells.iter_mut().zip(&strip) {
            *d = *s;
        }
        let settled = self.trans.is_none() && !self.sliding;
        let motion = (sel == Sel::Weather && self.strip_rows.is_some()).then(|| MotionHint {
            settled,
            ..self.weather.motion_hint()
        });
        let lw = LwOut {
            motion,
            strip: Some(cells),
            brightness_scale: scale as f32,
            strip_rows: self.strip_rows,
            strip_palette: self.strip_rows.and(self.strip_palette.clone()),
        };
        let shown = |s: &LwStatus| (s.scene.clone(), s.world.clone(), s.loop_index, s.loop_len);
        let was = shown(&self.status);
        self.status.scene = sel.id().to_string();
        self.status.world = match sel {
            Sel::Weather => Some(self.weather.world_id().into()),
            Sel::Almanac => Some("skyline".into()),
            _ => None,
        };
        self.status.event = (sel == Sel::Weather)
            .then(|| self.weather.event().map(String::from))
            .flatten();
        self.status.playlist = match mode {
            LwMode::Playlist(p) => playlist_name(*p).to_string(),
            LwMode::TestCard { id, .. } => format!("test-card:{id}"),
        };
        self.status.brightness_scale = lw.brightness_scale;
        self.status.est_ftp_w = self.sched.est_ftp_w();
        let pos = self.sched.pos();
        self.status.loop_index = pos.map(|p| p.0);
        self.status.loop_len = pos.map(|p| p.1);
        self.status.world_back = self.rot.can_back();
        let utc = m::floor(wall.utc_s) as i64;
        self.status.events_paused_until = inputs.paused_until.filter(|&u| inputs.paused && u > utc);
        (self.status.washer, self.status.p0, self.status.p1) = {
            let (w, p0, p1) = self.sched.status();
            (Some(w.to_string()), p0, p1)
        };
        self.moved |= shown(&self.status) != was;
        self.sel = Some(sel);
        let us = t_real.elapsed().as_micros().min(u128::from(u32::MAX)) as u32;
        if self.ring.len() < RING {
            self.ring.push(us);
        } else {
            self.ring[self.ring_pos] = us;
            self.ring_pos = (self.ring_pos + 1) % RING;
        }
        self.cache = Some(Cache {
            at: now,
            rev: inputs.rev,
            mode: mode.clone(),
            out: lw.clone(),
            px: out.px.clone(),
        });
        lw
    }

    /// Picks the rotation's world at a Home loop boundary (held while paused) and mounts the world to show.
    fn update_world(&mut self, sel: &Sel, inp: &LwInputs, wall: &Wall, now: Instant) {
        if self.new_loop && matches!(sel, Sel::Weather | Sel::Almanac) {
            self.new_loop = false;
            // A pause holds the world through loop boundaries and settings edits; the next
            // boundary after it applies them.
            if inp.paused && self.rot.picked() {
                return self.mount(sel);
            }
            let l = wall.local;
            let lat = site_of(inp, now).map(|s| s.lat);
            let w = self.rot.pick(
                &inp.settings.rotation,
                (l.year, l.month, l.day),
                lat,
                true,
                &mut self.amb,
            );
            self.rot_world = static_world(&w).unwrap_or("skyline");
        }
        self.mount(sel);
    }

    /// Asks the weather scene for the world to show.
    fn mount(&mut self, sel: &Sel) {
        let want = self
            .over_world
            // an alert or a test card only interrupts the shown world
            .filter(|_| matches!(sel, Sel::Weather | Sel::Alert(_) | Sel::Card(_)))
            .unwrap_or(self.rot_world);
        if want != self.world {
            self.world = want;
            self.weather.set_world(want);
            self.force = None;
        }
    }

    /// Mounts the requested world once it is ready and returns the scene to show: coming to the
    /// weather scene, the one on screen stays while the world is still being built.
    fn hand_over(&mut self, sel: Sel, world: &WorldIn, dt: f64) -> Sel {
        let weather = sel == Sel::Weather;
        let nothing = weather && matches!(self.sel, None | Some(Sel::Card(_) | Sel::Alert(_)));
        let swapped =
            self.weather
                .poll(world, self.t, dt, weather, nothing && !self.weather.drawn());
        // Weather to weather has no scene change to dissolve with.
        if swapped && weather && self.sel == Some(Sel::Weather) {
            self.start_dissolve();
        }
        match &self.sel {
            Some(p @ (Sel::Almanac | Sel::Data(_) | Sel::Night | Sel::Fonts))
                if weather && self.weather.waiting() =>
            {
                p.clone()
            }
            _ => sel,
        }
    }

    fn start_dissolve(&mut self) {
        if self.last_fb.is_empty() {
            return;
        }
        self.trans = Some(Trans {
            kind: Kind::Dissolve,
            start: self.t,
            dur: DISSOLVE_S,
            from_scale: f64::from(self.status.brightness_scale).clamp(0.0, 1.0),
            prev: self.last_fb.clone(),
        });
    }

    /// Scene changed: start a transition from the last shown frame.
    fn switch(&mut self, new: &Sel) {
        self.sel_t0 = self.t;
        self.trans = None;
        if self.last_fb.is_empty() || matches!(new, Sel::Card(_) | Sel::Alert(_)) {
            return;
        }
        let from_scale = f64::from(self.status.brightness_scale).clamp(0.0, 1.0);
        let kind = if *new == Sel::Night {
            Kind::Fade
        } else {
            Kind::Dissolve
        };
        // A previous scene that was itself a card cuts instead of fading.
        if matches!(self.sel, Some(Sel::Card(_)) | None) {
            return;
        }
        self.trans = Some(Trans {
            kind,
            start: self.t,
            dur: if kind == Kind::Fade {
                NIGHT_FADE_S
            } else {
                DISSOLVE_S
            },
            from_scale,
            prev: self.last_fb.clone(),
        });
    }

    /// Mixes the transition source into the canvas; returns the scale to use.
    fn blend(&mut self, scale: f64) -> f64 {
        let Some(tr) = &self.trans else {
            return scale;
        };
        let p = ((self.t - tr.start) / tr.dur).clamp(0.0, 1.0);
        if p >= 1.0 {
            self.trans = None;
            return scale;
        }
        self.tmp.clone_from(&self.cv.fb);
        match tr.kind {
            Kind::Dissolve => self.cv.dissolve(&tr.prev, &self.tmp, p),
            Kind::Fade => lerp_bytes(&mut self.cv.fb, &tr.prev, &self.tmp, p),
        }
        tr.from_scale + (scale - tr.from_scale) * p
    }

    /// Whether temperatures show in Fahrenheit (the `temp_unit` setting, `auto` follows Home Assistant).
    fn temp_f(&self, inp: &LwInputs, now: Instant) -> bool {
        inp.settings.temp_unit.resolve(inp.data.units(now)) == crate::models::LwTempUnit::F
    }

    /// Scene built from the pushed data; `None` when its block is missing or stale.
    /// Hash of everything `build_data` reads for `id` (block contents, not their stamps).
    fn data_fp(&self, id: &str, inp: &LwInputs, wall: &Wall, now: Instant) -> u64 {
        use std::hash::{Hash, Hasher};
        let d = &inp.data;
        let s = &inp.settings;
        let min = (wall.utc_s / 60.0).floor() as i64;
        let wv = || format!("{:?}", self.sched.washer_view());
        let txt = match id {
            "washer" => format!("{:?}{}{min}", s.clock, wv()),
            "dryer" => format!(
                "{:?}{:?}{}{}{min}",
                d.dryer(now),
                s.clock,
                s.dryer_typical_min,
                wv()
            ),
            "calendar" => format!("{:?}{:?}{min}", d.calendar(now), s.clock),
            "air" => format!("{:?}", d.air(now)),
            "energy" => format!("{:?}{:?}", d.energy(now), self.sched.hist.buckets),
            "digest" => format!("{:?}{min}", d.house(now)),
            "nowplaying" => format!(
                "{:?}{:?}",
                d.media(now).map(|m| m.0),
                d.images.0.get(Slot::NowPlaying).map(|g| g.0)
            ),
            "gallery" => format!(
                "{:?}{:?}{}",
                // The revision and the held image's identity (a re-treat keeps the revision).
                d.images
                    .0
                    .gallery_shown()
                    .map(|g| (g.0, std::sync::Arc::as_ptr(&g.1) as usize)),
                d.images.0.gallery_opts(),
                d.images.0.mosaic_kb()
            ),
            "printer" => format!(
                "{:?}{:?}{:?}",
                d.printer(now),
                self.temp_f(inp, now),
                d.images.0.get(Slot::Printer).map(|g| g.0)
            ),
            "vacuum" => format!("{:?}", d.vacuum(now)),
            "ride" => format!(
                "{:?}",
                self.sched.ride_view(now, wall, inp, self.temp_f(inp, now))
            ),
            "ridesum" => format!("{:?}", self.sched.ride_sum_view(self.temp_f(inp, now))),
            _ => String::new(),
        };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        txt.hash(&mut h);
        h.finish()
    }

    fn build_data(
        &self,
        id: &str,
        inp: &LwInputs,
        wall: &Wall,
        now: Instant,
    ) -> Option<Box<dyn Scene>> {
        let d = &inp.data;
        let clk = clock_cfg(&inp.settings.clock);
        let input = match id {
            "washer" => SceneInput::Washer(self.sched.washer_view()?.clone()),
            "dryer" => {
                let mut v = DryerView::from_data(
                    d,
                    now,
                    wall,
                    inp.settings.dryer_typical_min,
                    self.sched.washer_view().cloned(),
                )?;
                v.clk = clk;
                SceneInput::Dryer(v)
            }
            "calendar" => {
                let mut v = CalendarView::from_data(d, now, wall)?;
                v.clk = clk;
                SceneInput::Calendar(v)
            }
            "air" => SceneInput::Air(AirView::from_data(d, now)?),
            "energy" => SceneInput::Energy(EnergyView::from_data(d, now, &self.sched.hist)?),
            "digest" => {
                let mut v = DigestView::from_data(d, now, wall.utc_s)?;
                v.t0 = self.sel_t0;
                SceneInput::Digest(v)
            }
            "gallery" => {
                let mut v = GalleryView::from_data(d)?;
                // The resolve-in plays once per change of photo, never on a timer.
                let rev = d.images.0.gallery_shown().map_or(0, |g| g.0);
                v.mo.resolve = rev != self.gal_rev.swap(rev, std::sync::atomic::Ordering::Relaxed);
                SceneInput::Gallery(v)
            }
            "nowplaying" => {
                SceneInput::NowPlaying(NowPlayingView::from_data(d, now, wall.utc_s, self.t)?)
            }
            "printer" => {
                SceneInput::Printer(PrinterView::from_data(d, now, self.temp_f(inp, now))?)
            }
            "vacuum" => SceneInput::Vacuum(VacuumView::from_data(d, now)?),
            "ride" => SceneInput::Ride(self.sched.ride_view(now, wall, inp, self.temp_f(inp, now))),
            "ridesum" => SceneInput::RideSummary(self.sched.ride_sum_view(self.temp_f(inp, now))?),
            _ => return None,
        };
        scenes::make(id, input)
    }

    /// Renders `sel` into the canvas (after lint and floor); returns the strip and panel scale (<= 1).
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        sel: &Sel,
        dt: f64,
        inp: &LwInputs,
        (wall, now): (&Wall, Instant),
        plan: &Plan,
        wctx: WeatherCtx,
        aview: Option<AlmanacView>,
        nclock: NightClock,
    ) -> (Vec<Rgb>, f64) {
        if let Sel::Data(id) = sel {
            // The ride scenes follow a live clock: rechecked every second.
            let per = if id.starts_with("ride") { 1.0 } else { 60.0 };
            let min = (wall.utc_s / per).floor() as i64;
            // Same selection (not a re-entry) of the same scene keeps its start time.
            let keep = self
                .data_scene
                .as_ref()
                .filter(|d| d.id == *id && d.t0 >= self.sel_t0);
            let img = inp.data.images.0.version();
            // Kept on screen while the next world is built (`hand_over`): its turn is over, so it
            // stays as it was.
            let lingering = self.over.is_none() && plan.base.scene != *id && keep.is_some();
            let recheck =
                !lingering && keep.is_none_or(|d| d.rev != inp.rev || d.min != min || d.img != img);
            if recheck {
                let fp = self.data_fp(id, inp, wall, now);
                if keep.is_some_and(|d| d.fp == fp) {
                    if let Some(d) = self.data_scene.as_mut() {
                        d.rev = inp.rev;
                        d.img = img;
                        d.min = min;
                    }
                } else {
                    let t0 = keep.map_or(self.t, |d| d.t0);
                    self.data_scene = self.build_data(id, inp, wall, now).map(|scene| DataScene {
                        id,
                        rev: inp.rev,
                        img,
                        min,
                        fp,
                        t0,
                        scene,
                    });
                }
            }
        }
        let t = if matches!(sel, Sel::Card(_)) {
            self.t - self.sel_t0
        } else {
            self.t
        };
        let mut fc = FrameCtx {
            t,
            dt,
            synced: inp.time.synced,
            ev: &mut self.ev,
            amb: &mut self.amb,
        };
        let zero = || vec![[0u8; 3]; STRIP_LEDS];
        let mut other: Option<Box<dyn Scene>> = None;
        let mut night_scale = None;
        match sel {
            Sel::Almanac => {
                let rebuild = self.alm.as_ref().is_none_or(|(r, _)| *r != inp.rev);
                if rebuild {
                    self.alm = aview
                        .and_then(|v| scenes::make("almanac", SceneInput::Almanac(v)))
                        .map(|s| (inp.rev, s));
                }
            }
            Sel::Night => {
                other = scenes::make("night", SceneInput::Night(nclock));
                night_scale = Some(f64::from(inp.settings.night.brightness_pct) / 100.0);
            }
            Sel::Fonts => other = scenes::make("fonts", SceneInput::None),
            Sel::Card(id) => other = testcards::make(id, nclock.cfg, nclock),
            Sel::Data(id) => {
                // The dryer counts its minutes from the scene's own start.
                if *id == "dryer" {
                    if let Some(d) = &self.data_scene {
                        fc.t = self.t - d.t0;
                    }
                }
            }
            Sel::Alert(g) => {
                if self.tk_scene.as_ref().is_none_or(|(n, ..)| n != g) {
                    self.tk_scene = plan.takeover.clone().and_then(|mut v| {
                        v.t0 = self.t;
                        scenes::make("alert", SceneInput::Alert(v)).map(|s| (*g, self.t, s))
                    });
                }
                night_scale = Some(f64::from(plan.bright_k));
            }
            Sel::Weather => {}
        }
        if *sel == Sel::Weather {
            if self.away > 0.0 {
                self.weather.shift(self.away);
                self.away = 0.0;
            }
        } else {
            self.away += dt;
        }
        self.weather.ctx = WeatherCtx {
            world_id: self.world,
            // Dissolves, a user pause and a takeover or banner freeze the scheduler.
            paused: inp.paused || self.trans.is_some() || plan.pause_events,
            force: self.force,
            trigger: self.trig_n,
            ..wctx
        };
        // P1 banner: stamp its start the first frame it shows.
        let banner = match (&plan.overlay, sel) {
            (Some(v), s) if !matches!(s, Sel::Card(_) | Sel::Alert(_)) => {
                if self.ban.is_none_or(|(g, _)| g != plan.overlay_gen) {
                    self.ban = Some((plan.overlay_gen, self.t));
                }
                let mut v = v.clone();
                v.t0 = self.ban.map_or(self.t, |b| b.1);
                Some(v)
            }
            _ => {
                self.ban = None;
                None
            }
        };
        self.sliding = banner.as_ref().is_some_and(|b| {
            let age = self.t - b.t0;
            age < banner::SLIDE_S || (age > b.dur - banner::SLIDE_S && age < b.dur)
        });
        let corner = plan.corner.filter(|_| *sel == Sel::Night);
        let base: &mut dyn Scene = match (sel, &mut other, &mut self.alm) {
            (Sel::Almanac, _, Some((_, a))) => a.as_mut(),
            (Sel::Data(_), _, _) if self.data_scene.is_some() => {
                self.data_scene.as_mut().map(|d| d.scene.as_mut()).unwrap()
            }
            (Sel::Alert(_), _, _) if self.tk_scene.is_some() => {
                self.tk_scene.as_mut().map(|d| d.2.as_mut()).unwrap()
            }
            (_, Some(o), _) => o.as_mut(),
            _ => &mut self.weather,
        };
        let mut sc = Over {
            base,
            banner: banner.as_ref(),
            corner,
        };
        let (bright, rows) = (sc.flags().bright, sc.flags().strip_rows);
        if sc.strip_palette() != self.strip_palette.as_deref() {
            self.strip_palette = sc.strip_palette().map(std::sync::Arc::from);
        }
        let tod = self
            .over_look
            .1
            .filter(|_| *sel == Sel::Weather)
            .unwrap_or_else(|| tod_of(inp, wall, now));
        let aw = self
            .lux_smooth
            .step(&inp.settings.floor, inp.data.ambient_lux(now), tod, now);
        let (floor, boost, spread) = floor_params(&inp.settings.floor, tod, *sel == Sel::Night, aw);
        let tone = photo_tone(
            &inp.settings.gallery,
            day_weight(tod, *sel == Sel::Night, aw),
        );
        let mut strip = render_frame_tone(
            &mut sc,
            &mut self.cv,
            &mut fc,
            (floor, boost, spread),
            tone,
            &mut self.memo,
        );
        if *sel == Sel::Night {
            strip = zero();
        }
        let tk_t = self.tk_scene.as_ref().map_or(0.0, |s| self.t - s.1);
        sched::apply_strip(plan.strip, &mut strip, tk_t);
        self.strip_rows = (*sel != Sel::Night && plan.strip == sched::StripOverride::None)
            .then_some(rows)
            .flatten();
        // The scale only ever dims: Night and the night card never exceed the user's brightness.
        let scale = night_scale.unwrap_or(bright).clamp(0.0, 1.0);
        (strip, scale)
    }
}

/// Base scene plus the P1 banner slid over it, or the Night corner icon.
struct Over<'a> {
    base: &'a mut dyn Scene,
    banner: Option<&'a BannerView>,
    corner: Option<P1Kind>,
}

impl Scene for Over<'_> {
    fn id(&self) -> &'static str {
        self.base.id()
    }
    fn flags(&self) -> scenes::SceneFlags {
        self.base.flags()
    }
    fn floor_cap(&self) -> f64 {
        self.base.floor_cap()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.base.draw(cv, c);
        if let Some(b) = self.banner {
            banner::overlay(cv, c.t, b);
        }
        if let Some(k) = self.corner {
            corner_icon(cv, k);
        }
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        self.base.strip(cv)
    }
    fn strip_palette(&self) -> Option<&[Rgb]> {
        self.base.strip_palette()
    }
}

/// 5x5 P1 icon in the top-right corner (Night).
fn corner_icon(cv: &mut Canvas, k: P1Kind) {
    let rows: [&str; 5] = match k {
        P1Kind::Garage => ["..#..", ".###.", "#####", "#.#.#", "#####"],
        P1Kind::Window => ["#####", "#.#.#", "#####", "#.#.#", "#####"],
        P1Kind::Event => ["#.#.#", "#####", "#...#", "#...#", "#####"],
        P1Kind::LaundryDone => [".###.", "#...#", "#.#.#", "#...#", ".###."],
    };
    let (x0, y0) = (W as f64 - 8.0, 3.0);
    for (j, r) in rows.iter().enumerate() {
        for (i, ch) in r.bytes().enumerate() {
            if ch == b'#' {
                cv.rect(x0 + i as f64, y0 + j as f64, 1, 1, p::WARN, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LwSettings;
    use crate::pages::LocalTime;
    use std::sync::Arc;

    fn wall(h: u8, m: u8) -> Wall {
        Wall {
            utc_s: 1_800_000_000.0,
            local: LocalTime {
                year: 2026,
                month: 12,
                day: 17,
                weekday: 4,
                hour: h,
                minute: m,
                second: 5,
            },
        }
    }

    fn inputs(rev: u64, synced: bool, ctl: Option<(u64, LwControl)>) -> LwInputs {
        let settings = LwSettings {
            site: Some(crate::models::LwSite {
                lat: 40.0,
                lon: -74.0,
            }),
            ..LwSettings::default()
        };
        LwInputs {
            settings,
            data: Arc::default(),
            rev,
            time: crate::lw::TimeStatus {
                synced,
                ..Default::default()
            },
            control: ctl,
            paused: false,
            paused_until: None,
            show_until: None,
        }
    }

    fn run(d: &mut Director, t: Instant, w: Wall, i: &LwInputs, m: &LwMode) -> (LwOut, Frame) {
        let mut f = Frame::blank();
        let o = d.render(t, w, i, m, &mut f);
        (o, f)
    }

    const AUTO: LwMode = LwMode::Playlist(LwPlaylist::Auto);

    #[test]
    fn only_the_weather_scene_carries_a_motion_hint() {
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        let mut d = Director::new();
        let (o, _) = run(&mut d, t0, wall(12, 0), &i, &AUTO);
        let h = o.motion.expect("weather");
        assert!(h.sky.is_some());
        let later = t0 + Duration::from_secs(1);
        let (o, _) = run(&mut d, later, wall(23, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "night");
        assert_eq!(o.motion, None);
    }

    #[test]
    fn the_motion_hint_is_unsettled_while_a_dissolve_runs() {
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        let mut d = Director::new();
        let settled = |o: LwOut| o.motion.map(|h| h.settled);
        assert_eq!(
            settled(run(&mut d, t0, wall(12, 0), &i, &AUTO).0),
            Some(true)
        );
        d.start_dissolve();
        let during = t0 + Duration::from_millis(100);
        assert_eq!(
            settled(run(&mut d, during, wall(12, 0), &i, &AUTO).0),
            Some(false)
        );
        let mut t = during;
        for _ in 0..10 {
            t += Duration::from_millis(100);
            run(&mut d, t, wall(12, 0), &i, &AUTO);
        }
        let after = t + Duration::from_millis(100);
        assert_eq!(
            settled(run(&mut d, after, wall(12, 0), &i, &AUTO).0),
            Some(true)
        );
    }

    #[test]
    fn night_window_wraps_midnight() {
        let i = inputs(1, true, None);
        assert!(in_night_window(&i, &wall(23, 0)));
        assert!(in_night_window(&i, &wall(6, 59)));
        assert!(!in_night_window(&i, &wall(7, 0)));
        assert!(!in_night_window(&i, &wall(21, 29)));
        assert!(in_night_window(&i, &wall(21, 30)));
        let mut off = inputs(1, true, None);
        off.settings.night.enabled = false;
        assert!(!in_night_window(&off, &wall(23, 0)));
    }

    #[test]
    fn auto_night_dims_and_zeroes_strip_without_exceeding_user_brightness() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        let (o, f) = run(&mut d, t0, wall(23, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "night");
        assert!((o.brightness_scale - 0.15).abs() < 1e-6);
        assert!(o.strip.unwrap().iter().all(|c| *c == [0; 3]));
        assert!(f.px.iter().any(|p| *p != [0; 3]));
        let mut s = i.clone();
        s.settings.night.brightness_pct = 100;
        s.rev = 2;
        let (o, _) = run(&mut d, t0 + Duration::from_secs(1), wall(23, 0), &s, &AUTO);
        assert!(o.brightness_scale <= 1.0);
    }

    #[test]
    fn day_is_weather_at_full_scale_and_enters_night_with_a_crossfade() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        let (o, _) = run(&mut d, t0, wall(12, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "weather");
        assert_eq!(o.brightness_scale, 1.0);
        let t1 = t0 + Duration::from_millis(100);
        let (o, _) = run(&mut d, t1, wall(23, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "night");
        assert!(o.brightness_scale >= 0.15 && o.brightness_scale <= 1.0);
        let mut t = t1;
        let mut last = o.brightness_scale;
        for _ in 0..120 {
            t += Duration::from_millis(100);
            last = run(&mut d, t, wall(23, 0), &i, &AUTO).0.brightness_scale;
        }
        assert!((last - 0.15).abs() < 1e-6);
    }

    #[test]
    fn frames_within_33ms_are_reused() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        let (_, a) = run(&mut d, t0, wall(12, 0), &i, &AUTO);
        let n = d.ring.len();
        let (_, b) = run(
            &mut d,
            t0 + Duration::from_millis(16),
            wall(12, 0),
            &i,
            &AUTO,
        );
        assert_eq!(d.ring.len(), n);
        assert_eq!(a, b);
        run(
            &mut d,
            t0 + Duration::from_millis(40),
            wall(12, 0),
            &i,
            &AUTO,
        );
        assert_eq!(d.ring.len(), n + 1);
    }

    #[test]
    fn sync_dot_only_when_unsynced() {
        let t0 = Instant::now();
        let px = |synced| {
            let mut d = Director::new();
            let (_, f) = run(&mut d, t0, wall(12, 0), &inputs(1, synced, None), &AUTO);
            f.px[128 + 1]
        };
        assert_ne!(px(false), px(true));
    }

    #[test]
    fn photo_tone_follows_the_day_weight() {
        let g = crate::models::LwGallery::default();
        assert_eq!(photo_tone(&g, day_weight(Tod::Night, false, None)).f, 0.20);
        assert_eq!(photo_tone(&g, day_weight(Tod::Day, false, None)).f, 0.40);
        assert_eq!(
            photo_tone(&g, day_weight(Tod::Day, true, Some(1.0))).f,
            0.20
        );
        let mid = photo_tone(&g, day_weight(Tod::Day, false, Some(0.5)));
        assert!((mid.f - 0.30).abs() < 1e-9 && mid.gamma == 0.85);
    }

    #[test]
    fn floor_follows_time_of_day() {
        let f = crate::models::LwFloor {
            day: 0.5,
            night: 0.22,
            chroma_boost: 1.6,
            spread: 0.1,
            ..Default::default()
        };
        assert_eq!(floor_params(&f, Tod::Day, false, None), (0.5, 1.6, 0.1));
        assert_eq!(floor_params(&f, Tod::Night, false, None), (0.22, 1.0, 0.1));
        assert_eq!(floor_params(&f, Tod::Day, true, None), (0.22, 1.0, 0.1));
        let (l, b, _) = floor_params(&f, Tod::Dusk, false, None);
        assert!((l - 0.36).abs() < 1e-9 && (b - 1.3).abs() < 1e-9);
        // Adaptive off: lux is ignored.
        assert_eq!(floor_params(&f, Tod::Day, false, None), (0.5, 1.6, 0.1));
    }

    #[test]
    fn floor_adaptive_follows_lux() {
        let f = crate::models::LwFloor {
            spread: 0.1,
            adaptive: true,
            ..Default::default()
        };
        assert_eq!(
            floor_params(&f, Tod::Day, false, Some(0.0)),
            (0.22, 1.0, 0.1)
        );
        assert_eq!(
            floor_params(&f, Tod::Day, false, Some(0.0)),
            (0.22, 1.0, 0.1)
        );
        assert_eq!(
            floor_params(&f, Tod::Night, false, Some(1.0)),
            (0.5, 1.6, 0.1)
        );
        assert_eq!(
            floor_params(&f, Tod::Night, false, Some(1.0)),
            (0.5, 1.6, 0.1)
        );
        let (l, b, _) = floor_params(&f, Tod::Night, false, Some(0.5));
        assert!((l - 0.36).abs() < 1e-9 && (b - 1.3).abs() < 1e-9);
        // Night scene forces night; stale/missing lux falls back to time of day.
        assert_eq!(
            floor_params(&f, Tod::Day, true, Some(1.0)),
            (0.22, 1.0, 0.1)
        );
        assert_eq!(floor_params(&f, Tod::Day, false, None), (0.5, 1.6, 0.1));
        assert_eq!(floor_params(&f, Tod::Night, false, None), (0.22, 1.0, 0.1));
    }

    fn adaptive_floor() -> crate::models::LwFloor {
        crate::models::LwFloor {
            adaptive: true,
            ..Default::default()
        }
    }

    #[test]
    fn lux_weight_guards_nonpositive() {
        let f = adaptive_floor();
        for l in [0.0, -3.0, f64::NAN] {
            assert_eq!(lux_weight(l, f.lux_low, f.lux_high), 0.0);
        }
        assert_eq!(lux_weight(1e5, f.lux_low, f.lux_high), 1.0);
    }

    #[test]
    fn lux_smooth_init_no_jump_and_off_is_tod() {
        let f = adaptive_floor();
        let t0 = Instant::now();
        let mut s = LuxSmooth::default();
        // Dusk init = 0.5 even though lux says 0.
        assert_eq!(s.step(&f, Some(0.0), Tod::Dusk, t0), Some(0.5));
        let w = s
            .step(&f, Some(0.0), Tod::Dusk, t0 + Duration::from_secs(1))
            .unwrap();
        assert!(w < 0.5 && w > 0.49);
        // Stale resets; becoming fresh re-inits from time of day.
        assert_eq!(
            s.step(&f, None, Tod::Day, t0 + Duration::from_secs(2)),
            None
        );
        assert_eq!(
            s.step(&f, Some(0.0), Tod::Day, t0 + Duration::from_secs(3)),
            Some(1.0)
        );
        // Adaptive off: always None.
        let off = crate::models::LwFloor::default();
        assert_eq!(
            s.step(&off, Some(100.0), Tod::Day, t0 + Duration::from_secs(4)),
            None
        );
        assert_eq!(s.ws, None);
    }

    #[test]
    fn lux_smooth_step_response_63pct() {
        let f = adaptive_floor();
        let t0 = Instant::now();
        let mut s = LuxSmooth::default();
        s.step(&f, Some(1e5), Tod::Night, t0); // init 0
        let mut w = 0.0;
        for i in 1..=120 {
            w = s
                .step(&f, Some(1e5), Tod::Night, t0 + Duration::from_secs(i))
                .unwrap();
        }
        assert!((w - 0.632).abs() < 0.02, "{w}");
    }

    #[test]
    fn lux_smooth_long_gap_restarts_at_target() {
        let f = adaptive_floor();
        let t0 = Instant::now();
        let mut s = LuxSmooth::default();
        s.step(&f, Some(0.0), Tod::Night, t0); // init 0
        let w = s
            .step(&f, Some(1e5), Tod::Day, t0 + Duration::from_secs(8 * 3600))
            .unwrap();
        assert_eq!(w, 1.0);
    }

    #[test]
    fn lux_smooth_flapping_is_small_ripple() {
        let f = adaptive_floor();
        let t0 = Instant::now();
        let mut s = LuxSmooth::default();
        s.step(&f, Some(0.0), Tod::Night, t0);
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in 1..=1800u64 {
            let lux = if (i / 4) % 2 == 0 { 0.0 } else { 5.0 };
            let w = s
                .step(&f, Some(lux), Tod::Night, t0 + Duration::from_secs(i))
                .unwrap();
            if i > 600 {
                lo = lo.min(w);
                hi = hi.max(w);
            }
        }
        assert!(hi - lo < 0.05, "{}", hi - lo);
    }

    #[test]
    fn first_control_after_start_applies() {
        let mut d = Director::new();
        let t0 = Instant::now();
        run(&mut d, t0, wall(12, 0), &inputs(1, true, None), &AUTO);
        let show = Some((
            1,
            LwControl::Show {
                scene: "fonts".into(),
                hold_s: 30,
                world: None,
                sky: None,
                tod: None,
            },
        ));
        run(
            &mut d,
            t0 + Duration::from_secs(1),
            wall(12, 0),
            &inputs(1, true, show),
            &AUTO,
        );
        assert_eq!(d.status().scene, "fonts");
    }

    #[test]
    fn control_applies_once_per_seq() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let show = |seq| {
            Some((
                seq,
                LwControl::Show {
                    scene: "fonts".into(),
                    hold_s: 30,
                    world: None,
                    sky: None,
                    tod: None,
                },
            ))
        };
        run(&mut d, t0, wall(12, 0), &inputs(1, true, show(1)), &AUTO);
        // The first sequence seen is the baseline and is not replayed.
        assert_eq!(d.status().scene, "weather");
        let t1 = t0 + Duration::from_secs(1);
        run(&mut d, t1, wall(12, 0), &inputs(1, true, show(2)), &AUTO);
        assert_eq!(d.status().scene, "fonts");
        let rel = Some((3, LwControl::Release));
        let t2 = t1 + Duration::from_secs(1);
        run(
            &mut d,
            t2,
            wall(12, 0),
            &inputs(1, true, rel.clone()),
            &AUTO,
        );
        assert_eq!(d.status().scene, "weather");
        // Same seq again does nothing, even though Show is re-sent later with a new seq.
        run(
            &mut d,
            t2 + Duration::from_secs(1),
            wall(12, 0),
            &inputs(1, true, rel),
            &AUTO,
        );
        assert_eq!(d.status().scene, "weather");
    }

    #[test]
    fn show_expires_after_hold() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let ctl = |seq, c| inputs(1, true, Some((seq, c)));
        run(&mut d, t0, wall(12, 0), &ctl(1, LwControl::Release), &AUTO);
        let s = LwControl::Show {
            scene: "fonts".into(),
            hold_s: 5,
            world: None,
            sky: None,
            tod: None,
        };
        run(
            &mut d,
            t0 + Duration::from_secs(1),
            wall(12, 0),
            &ctl(2, s.clone()),
            &AUTO,
        );
        assert_eq!(d.status().scene, "fonts");
        run(
            &mut d,
            t0 + Duration::from_secs(7),
            wall(12, 0),
            &ctl(2, s),
            &AUTO,
        );
        assert_eq!(d.status().scene, "weather");
    }

    #[test]
    fn test_card_runs_until_expiry_and_night_card_dims() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let m = LwMode::TestCard {
            id: "night".into(),
            until: t0 + Duration::from_secs(10),
        };
        let i = inputs(1, true, None);
        let (o, _) = run(&mut d, t0, wall(12, 0), &i, &m);
        assert_eq!(d.status().scene, "night");
        assert!((o.brightness_scale - 0.15).abs() < 1e-6);
        let (o, _) = run(&mut d, t0 + Duration::from_secs(11), wall(12, 0), &i, &m);
        assert_eq!(d.status().scene, "weather");
        assert_eq!(o.brightness_scale, 1.0);
    }

    #[test]
    fn home_rotation_alternates_when_almanac_exists() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let m = LwMode::Playlist(LwPlaylist::Home);
        let i = inputs(1, true, None);
        run(&mut d, t0, wall(23, 0), &i, &m);
        assert_eq!(d.status().scene, "weather");
        run(&mut d, t0 + Duration::from_secs(25), wall(23, 0), &i, &m);
        let want = if d.alm_supported {
            "almanac"
        } else {
            "weather"
        };
        assert_eq!(d.status().scene, want);
        // No site: never almanac.
        let mut d = Director::new();
        let mut ns = inputs(1, true, None);
        ns.settings.site = None;
        run(&mut d, t0, wall(12, 0), &ns, &m);
        run(&mut d, t0 + Duration::from_secs(25), wall(12, 0), &ns, &m);
        assert_eq!(d.status().scene, "weather");
    }

    fn ctl(seq: u64, c: LwControl) -> LwInputs {
        inputs(1, true, Some((seq, c)))
    }

    #[test]
    fn world_changes_only_at_home_loop_boundaries() {
        use crate::models::LwRotationMode;
        let mut d = Director::new();
        let t0 = Instant::now();
        let m = LwMode::Playlist(LwPlaylist::Home);
        let mut i = inputs(1, true, None);
        i.settings.rotation.mode = LwRotationMode::RandomLoop;
        i.settings.rotation.pool = vec!["skyline".into(), "lakeside".into()];
        let mut seen = Vec::new();
        for k in 0..130u64 {
            run(
                &mut d,
                t0 + Duration::from_millis(k * 1000),
                wall(12, 0),
                &i,
                &m,
            );
            seen.push((k, d.world));
        }
        let changes: Vec<u64> = seen
            .windows(2)
            .filter(|w| w[0].1 != w[1].1)
            .map(|w| w[1].0)
            .collect();
        assert!(changes.len() >= 3, "{changes:?}");
        assert!(changes.iter().all(|k| k % 30 == 0), "{changes:?}");
    }

    #[test]
    fn next_and_prev_world_step_the_rotation() {
        use crate::models::LwRotationMode;
        let mut d = Director::new();
        let t0 = Instant::now();
        let m = LwMode::Playlist(LwPlaylist::Home);
        let mut i = inputs(1, true, None);
        i.settings.rotation.mode = LwRotationMode::RandomLoop;
        i.settings.rotation.pool = vec!["skyline".into(), "lakeside".into()];
        run(&mut d, t0, wall(12, 0), &i, &m);
        let w0 = d.world;
        assert!(!d.status().world_back);
        let mut j = i.clone();
        j.control = Some((5, LwControl::NextWorld));
        run(&mut d, t0 + Duration::from_millis(100), wall(12, 0), &j, &m);
        let w1 = d.world;
        assert_ne!(w0, w1);
        assert!(d.status().world_back);
        let mut j = i.clone();
        j.control = Some((6, LwControl::PrevWorld));
        run(&mut d, t0 + Duration::from_millis(200), wall(12, 0), &j, &m);
        assert_eq!(d.world, w0);
    }

    /// A Director driven once a second.
    struct Sim {
        d: Director,
        t0: Instant,
        k: u64,
        seq: u64,
        day: u8,
        m: LwPlaylist,
        i: LwInputs,
    }

    impl Sim {
        /// Home loop of `scenes` (10 s each) under `mode`.
        fn new(mode: crate::models::LwRotationMode, row: u8, scenes: &[&str]) -> Sim {
            let mut i = inputs(1, true, None);
            i.settings.rotation.mode = mode;
            i.settings.rotation.worlds_in_a_row = row;
            for e in &mut i.settings.home_loop {
                e.enabled = scenes.contains(&e.scene.as_str());
                e.duration_s = 10;
            }
            let mut s = Sim {
                d: Director::new(),
                t0: Instant::now(),
                k: 0,
                seq: 0,
                day: 17,
                m: LwPlaylist::Home,
                i,
            };
            s.frame();
            s
        }
        fn frame(&mut self) {
            let mut w = wall(12, 0);
            w.local.day = self.day;
            let m = LwMode::Playlist(self.m);
            let t = self.t0 + Duration::from_millis(self.k);
            run(&mut self.d, t, w, &self.i, &m);
        }
        /// `secs` one-second frames; the world after each.
        fn run(&mut self, secs: u64) -> Vec<&'static str> {
            (0..secs)
                .map(|_| {
                    self.k += 1000;
                    self.frame();
                    self.d.world
                })
                .collect()
        }
        /// New settings, as a save from the API would bring them.
        fn edit(&mut self, f: impl FnOnce(&mut LwSettings)) {
            f(&mut self.i.settings);
            self.i.rev += 1;
        }
        fn scene(&self) -> String {
            self.d.status().scene
        }
        fn send(&mut self, c: LwControl) -> &'static str {
            self.seq += 1;
            self.i.control = Some((self.seq, c));
            self.k += 100;
            self.frame();
            self.d.world
        }
    }

    /// Lengths and worlds of the runs of one world.
    fn runs(v: &[&'static str]) -> Vec<(&'static str, usize)> {
        let mut out: Vec<(&'static str, usize)> = Vec::new();
        for w in v {
            match out.last_mut() {
                Some(l) if l.0 == *w => l.1 += 1,
                _ => out.push((w, 1)),
            }
        }
        out
    }

    #[test]
    fn a_fixed_world_steps_for_the_rest_of_the_loop_only() {
        use crate::models::LwRotationMode::Fixed;
        let mut s = Sim::new(Fixed, 1, &["weather"]);
        s.run(7);
        let w = s.send(LwControl::NextWorld);
        assert_ne!(w, "skyline");
        assert_eq!(s.d.status().world.as_deref(), Some(w));
        // The full dwell from the step, then home again.
        assert_eq!(s.run(9), vec![w; 9]);
        assert_eq!(s.run(2).last(), Some(&"skyline"));
        assert_eq!(s.i.settings.rotation.fixed_world, "skyline");
    }

    #[test]
    fn a_step_while_paused_stays_paused_on_the_new_world() {
        use crate::models::LwRotationMode::{DailyShuffle, Fixed, RandomLoop};
        for mode in [Fixed, DailyShuffle, RandomLoop] {
            let mut s = Sim::new(mode, 1, &["weather"]);
            s.run(3);
            s.i.paused = true;
            let w0 = s.d.world;
            assert_eq!(s.run(30), vec![w0; 30], "{mode:?}");
            let w1 = s.send(LwControl::NextWorld);
            assert_ne!(w1, w0, "{mode:?}");
            s.day += 1;
            assert_eq!(s.run(60), vec![w1; 60], "{mode:?}");
            assert_eq!(s.send(LwControl::PrevWorld), w0, "{mode:?}");
            assert_eq!(s.run(30), vec![w0; 30], "{mode:?}");
        }
    }

    #[test]
    fn a_loop_boundary_reached_while_paused_keeps_the_world() {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 1, &["weather", "almanac"]);
        s.run(12);
        assert_eq!(s.d.status().scene, "almanac");
        let w = s.d.world;
        s.i.paused = true;
        // Skipping wraps into a new loop.
        s.send(LwControl::NextScene);
        assert_eq!(s.d.status().scene, "weather");
        assert_eq!(s.d.world, w);
    }

    #[test]
    fn worlds_in_a_row_shows_that_many_each_for_weathers_duration() {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 3, &["weather", "almanac"]);
        let mut seen = vec![(s.d.status().scene, s.d.status().loop_index, s.d.world)];
        for _ in 0..85 {
            s.run(1);
            let st = s.d.status();
            assert_eq!(st.loop_len, Some(2));
            seen.push((st.scene, st.loop_index, s.d.world));
        }
        // Two turns: three worlds of 10 s, then 10 s of the almanac.
        for turn in [&seen[0..40], &seen[40..80]] {
            assert!(turn[..30]
                .iter()
                .all(|x| x.0 == "weather" && x.1 == Some(0)));
            assert!(turn[30..].iter().all(|x| x.0 == "almanac"));
            let w: Vec<_> = turn[..30].iter().map(|x| x.2).collect();
            let r = runs(&w);
            assert_eq!(r.iter().map(|x| x.1).collect::<Vec<_>>(), [10, 10, 10]);
            assert!(r[0].0 != r[1].0 && r[1].0 != r[2].0 && r[0].0 != r[2].0);
        }
        assert_ne!(seen[29].2, seen[40].2);
    }

    #[test]
    fn worlds_in_a_row_with_weather_alone_and_other_modes() {
        use crate::models::LwRotationMode::{DailyShuffle, RandomLoop};
        let mut s = Sim::new(RandomLoop, 4, &["weather"]);
        let r = runs(&s.run(100));
        assert!(
            r.len() >= 9 && r[1..r.len() - 1].iter().all(|x| x.1 == 10),
            "{r:?}"
        );
        let mut s = Sim::new(DailyShuffle, 4, &["weather"]);
        assert_eq!(runs(&s.run(60)).len(), 1);
    }

    #[test]
    fn a_step_takes_the_current_place_in_a_row() {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 3, &["weather", "almanac"]);
        s.run(14);
        let w = s.send(LwControl::NextWorld);
        // The second of three: its full dwell, then the third, then the almanac.
        assert_eq!(s.run(9), vec![w; 9]);
        assert_ne!(s.run(2)[1], w);
        assert_eq!(s.d.status().scene, "weather");
        s.run(10);
        assert_eq!(s.d.status().scene, "almanac");
    }

    #[test]
    fn a_scene_step_leaves_the_whole_weather_turn() {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 3, &["weather", "almanac"]);
        s.run(2);
        s.send(LwControl::NextScene);
        assert_eq!(s.d.status().scene, "almanac");
    }

    #[test]
    fn a_world_step_on_another_scene_goes_to_the_weather() {
        use crate::models::LwRotationMode::{Fixed, RandomLoop};
        for mode in [Fixed, RandomLoop] {
            for scenes in [&["weather", "almanac"][..], &["almanac"][..]] {
                let mut s = Sim::new(mode, 1, scenes);
                if scenes.len() > 1 {
                    s.run(12);
                }
                assert_eq!(s.d.status().scene, "almanac");
                let w0 = s.d.world;
                s.send(LwControl::NextWorld);
                let w = s.run(4)[3];
                assert_eq!(s.d.status().scene, "weather", "{mode:?} {scenes:?}");
                assert_ne!(w, w0);
                assert_eq!(s.run(3), vec![w; 3]);
            }
        }
    }

    #[test]
    fn rapid_world_steps_accumulate_and_the_last_one_mounts() {
        use crate::models::LwRotationMode::Fixed;
        let mut s = Sim::new(Fixed, 1, &["weather"]);
        for _ in 0..3 {
            s.send(LwControl::NextWorld);
        }
        let w = s.run(5)[4];
        assert_eq!(s.d.rot_world, w);
        for _ in 0..3 {
            s.send(LwControl::PrevWorld);
        }
        assert_eq!(s.run(5)[4], "skyline");
    }

    #[test]
    fn a_one_world_pool_still_steps_and_the_loop_returns_to_it() {
        use crate::models::LwRotationMode::{DailyShuffle, Fixed, RandomLoop, Season};
        for mode in [Fixed, DailyShuffle, Season, RandomLoop] {
            let mut s = Sim::new(mode, 1, &["weather"]);
            s.edit(|c| {
                c.rotation.pool = vec!["skyline".into()];
                c.rotation.seasons.winter = vec!["skyline".into()];
            });
            s.run(3);
            for dir in [LwControl::NextWorld, LwControl::PrevWorld] {
                let was = s.d.world;
                let w = s.send(dir);
                assert_ne!(w, was, "{mode:?}");
                assert_eq!(s.d.status().world.as_deref(), Some(w), "{mode:?}");
            }
            s.send(LwControl::NextWorld);
            s.run(12);
            assert_eq!(s.d.world, "skyline", "{mode:?}");
        }
    }

    #[test]
    fn settings_edits_while_paused_keep_the_held_world() {
        use crate::models::LwRotationMode::{Fixed, RandomLoop};
        let mut s = Sim::new(RandomLoop, 1, &["weather"]);
        s.run(3);
        s.i.paused = true;
        let w = s.d.world;
        s.edit(|c| c.rotation.worlds_in_a_row = 5);
        assert_eq!(s.run(3), vec![w; 3]);
        s.edit(|c| c.rotation.pool = vec!["tide".into()]);
        assert_eq!(s.run(3), vec![w; 3]);
        s.edit(|c| {
            c.rotation.mode = Fixed;
            c.rotation.fixed_world = "farm".into();
        });
        assert_eq!(s.run(30), vec![w; 30]);
        s.i.paused = false;
        assert_eq!(s.run(12).last(), Some(&"farm"));
    }

    #[test]
    fn changing_worlds_in_a_row_does_not_redraw() {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 1, &["weather"]);
        let w0 = s.run(3)[2];
        let w1 = s.send(LwControl::NextWorld);
        s.send(LwControl::PrevWorld);
        s.edit(|c| c.rotation.worlds_in_a_row = 4);
        assert_eq!(s.run(2), [w0; 2]);
        // What was stepped back from is still ahead.
        assert_eq!(s.send(LwControl::NextWorld), w1);
    }

    /// Weather second in the loop, held on it.
    fn held_on(scene: &str) -> Sim {
        use crate::models::LwRotationMode::RandomLoop;
        let mut s = Sim::new(RandomLoop, 1, &["weather", "almanac"]);
        s.edit(|c| {
            c.home_loop.sort_by_key(|e| e.scene != "almanac");
        });
        for _ in 0..60 {
            s.run(1);
            if s.scene() == scene {
                break;
            }
        }
        s.run(2);
        assert_eq!(s.scene(), scene);
        s.i.paused = true;
        s.run(2);
        s
    }

    #[test]
    fn a_pause_returns_to_the_held_scene_after_night_laundry_and_show() {
        for scene in ["weather", "almanac"] {
            for other in [LwPlaylist::Night, LwPlaylist::Laundry, LwPlaylist::Ride] {
                let mut s = held_on(scene);
                let w = s.d.world;
                s.m = other;
                s.run(40);
                s.m = LwPlaylist::Home;
                s.run(30);
                assert_eq!((s.scene(), s.d.world), (scene.into(), w), "{other:?}");
            }
            let mut s = held_on(scene);
            let w = s.d.world;
            s.send(LwControl::Show {
                scene: "fonts".into(),
                hold_s: 20,
                world: None,
                sky: None,
                tod: None,
            });
            s.run(40);
            assert_eq!((s.scene(), s.d.world), (scene.into(), w), "show");
        }
    }

    #[test]
    fn a_pause_returns_to_the_held_scene_after_an_alert() {
        let mut s = held_on("weather");
        let w = s.d.world;
        let idle = s.i.data.clone();
        s.i.data = with_data(&alarm(), s.t0).data;
        s.i.rev += 1;
        s.run(30);
        assert_eq!(s.scene(), "alert");
        s.i.data = idle;
        s.i.rev += 1;
        s.run(3);
        assert_eq!((s.scene().as_str(), s.d.world), ("weather", w));
    }

    #[test]
    fn a_second_step_in_the_night_renews_the_hold_and_a_scene_step_ends_it() {
        use crate::models::LwRotationMode::Fixed;
        let mut s = Sim::new(Fixed, 1, &["weather"]);
        s.m = LwPlaylist::Night;
        s.run(3);
        s.send(LwControl::NextWorld);
        s.run(7);
        assert_eq!(s.scene(), "weather");
        let w = s.send(LwControl::NextWorld);
        s.run(8);
        assert_eq!((s.scene().as_str(), s.d.world), ("weather", w));
        s.run(4);
        assert_eq!(s.scene(), "night");
        for c in [LwControl::NextScene, LwControl::PrevScene] {
            s.send(LwControl::NextWorld);
            s.run(2);
            s.send(c);
            s.run(1);
            assert_eq!(s.scene(), "night");
        }
    }

    #[test]
    fn a_world_change_is_flagged_at_once() {
        use crate::models::LwRotationMode::Fixed;
        let mut s = Sim::new(Fixed, 1, &["weather"]);
        s.run(2);
        s.d.take_moved();
        s.send(LwControl::NextWorld);
        s.run(5);
        assert!(s.d.take_moved());
    }

    #[test]
    fn a_change_of_what_shows_is_flagged_at_once() {
        use crate::models::LwRotationMode::Fixed;
        let mut s = Sim::new(Fixed, 1, &["weather", "almanac"]);
        assert!(s.d.take_moved());
        s.run(1);
        assert!(!s.d.take_moved());
        s.send(LwControl::NextScene);
        assert!(s.d.take_moved());
    }

    #[test]
    fn show_world_overrides_then_releases_and_dissolves() {
        let mut d = Director::new();
        let t0 = Instant::now();
        run(&mut d, t0, wall(12, 0), &ctl(1, LwControl::Release), &AUTO);
        assert_eq!(d.world, "skyline");
        let show = LwControl::Show {
            scene: "weather".into(),
            hold_s: 30,
            world: Some("lakeside".into()),
            sky: None,
            tod: None,
        };
        let t1 = t0 + Duration::from_secs(1);
        run(&mut d, t1, wall(12, 0), &ctl(2, show), &AUTO);
        assert_eq!(d.world, "lakeside");
        assert_eq!(d.status().world.as_deref(), Some("lakeside"));
        assert!(
            d.trans.is_some(),
            "weather to weather world change dissolves"
        );
        let t2 = t1 + Duration::from_secs(1);
        run(&mut d, t2, wall(12, 0), &ctl(3, LwControl::Release), &AUTO);
        assert_eq!(d.world, "skyline");
    }

    #[test]
    fn a_held_weather_scene_keeps_its_world() {
        let t0 = Instant::now();
        let mut d = Director::new();
        let mut i = ctl(1, LwControl::Release);
        i.settings.rotation.mode = crate::models::LwRotationMode::RandomLoop;
        run(&mut d, t0, wall(12, 0), &i, &AUTO);
        let show = LwControl::Show {
            scene: "weather".into(),
            hold_s: 30,
            world: None,
            sky: None,
            tod: None,
        };
        i.control = Some((2, show));
        let at = |ms| t0 + Duration::from_millis(ms);
        run(&mut d, at(1000), wall(12, 0), &i, &AUTO);
        let world = d.world;
        for k in 1..100 {
            run(&mut d, at(1000 + k * 100), wall(12, 0), &i, &AUTO);
            assert_eq!(d.world, world);
        }
        // The pick held back is made when the hold ends.
        i.control = Some((3, LwControl::Release));
        run(&mut d, at(12_000), wall(12, 0), &i, &AUTO);
        assert_ne!(d.world, world);
    }

    #[test]
    fn trigger_and_display_pause_reach_the_scheduler() {
        let mut d = Director::new();
        let t0 = Instant::now();
        run(&mut d, t0, wall(12, 0), &ctl(1, LwControl::Release), &AUTO);
        let mut t = t0;
        let mut step =
            |d: &mut Director, seq, paused: Option<Option<i64>>, c: Option<LwControl>| {
                t += Duration::from_millis(100);
                let mut i = inputs(1, true, c.map(|c| (seq, c)));
                i.paused = paused.is_some();
                i.paused_until = paused.flatten();
                run(d, t, wall(12, 0), &i, &AUTO);
            };
        // An open pause reports no end; a timed one reports it; a past end is never reported.
        step(&mut d, 2, Some(None), None);
        assert_eq!(d.status().events_paused_until, None);
        step(&mut d, 2, Some(Some(1_800_000_060)), None);
        assert_eq!(d.status().events_paused_until, Some(1_800_000_060));
        step(&mut d, 2, Some(Some(1_799_999_000)), None);
        assert_eq!(
            d.status().events_paused_until,
            None,
            "past timestamp hidden"
        );
        step(&mut d, 3, None, None);
        assert_eq!(d.status().events_paused_until, None);
        // Events fire while running, not while paused.
        step(
            &mut d,
            4,
            Some(None),
            Some(LwControl::TriggerEvent { id: String::new() }),
        );
        for _ in 0..5 {
            step(&mut d, 4, Some(None), None);
        }
        assert!(d.status().event.is_none(), "no event starts while paused");
        step(
            &mut d,
            5,
            None,
            Some(LwControl::TriggerEvent { id: String::new() }),
        );
        for _ in 0..5 {
            step(&mut d, 5, None, None);
        }
        assert!(d.status().event.is_some(), "random trigger starts an event");
    }

    #[test]
    fn storm_hail_reaches_the_world_and_pause_holds_it() {
        use crate::lw::data::{LwSnapshot, LwWeather};
        let t0 = Instant::now();
        let snap = LwSnapshot {
            weather: Some(Some(LwWeather {
                condition: Some("lightning-rainy".into()),
                ..Default::default()
            })),
            ..Default::default()
        };
        let mut i = with_data(&snap, t0);
        let mut d = Director::new();
        d.hail.wait = Some(0.2);
        let mut k = 0;
        let mut step = |d: &mut Director, i: &LwInputs| {
            k += 1;
            let t = t0 + Duration::from_millis(100 * k);
            run(d, t, wall(12, 0), i, &AUTO);
            d.weather.ctx.world.sky
        };
        assert_eq!(step(&mut d, &i), Some(Sky::Storm));
        assert!((0..5).any(|_| step(&mut d, &i) == Some(Sky::Hail)));
        // Less than two frames left: only the pause keeps it going.
        d.hail.left = 0.15;
        i.paused = true;
        for _ in 0..5 {
            assert_eq!(step(&mut d, &i), Some(Sky::Hail));
        }
        i.paused = false;
        step(&mut d, &i);
        assert_eq!(step(&mut d, &i), Some(Sky::Storm));
    }

    #[test]
    fn a_preview_changes_only_what_is_drawn_and_ends_with_the_hold() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        run(&mut d, t0, wall(12, 0), &i, &AUTO);
        let drawn = |d: &Director| {
            let c = &d.weather.ctx;
            let caption = c.ov.as_ref().map(|o| o.caption.clone());
            (c.world.sky, c.world.tod, caption)
        };
        let real = drawn(&d);
        let show = |seq, hold_s| {
            ctl(
                seq,
                LwControl::Show {
                    scene: "weather".into(),
                    hold_s,
                    world: Some("lakeside".into()),
                    sky: Some(Sky::Snow),
                    tod: Some(Tod::Night),
                },
            )
        };
        let at = |s| t0 + Duration::from_secs(s);
        let i = show(2, 5);
        let settings = i.settings.clone();
        run(&mut d, at(1), wall(12, 0), &i, &AUTO);
        let snow = (Some(Sky::Snow), Some(Tod::Night), Some("SNOW NOW".into()));
        assert_eq!(drawn(&d), snow);
        assert_eq!(d.weather.ctx.world.wx, Some(Sky::Snow.wx()));
        assert_eq!(i.settings, settings);
        // the hold runs out
        run(&mut d, at(7), wall(12, 0), &i, &AUTO);
        assert_eq!(drawn(&d), real);
        // Release ends it early
        run(&mut d, at(8), wall(12, 0), &show(3, 600), &AUTO);
        assert_eq!(drawn(&d), snow);
        run(
            &mut d,
            at(9),
            wall(12, 0),
            &ctl(4, LwControl::Release),
            &AUTO,
        );
        assert_eq!(drawn(&d), real);
    }

    #[test]
    fn a_show_that_brought_the_window_up_applies_on_the_first_frame() {
        let t0 = Instant::now();
        let mut i = ctl(
            2,
            LwControl::Show {
                scene: "weather".into(),
                hold_s: 600,
                world: Some("lakeside".into()),
                sky: Some(Sky::Hail),
                tod: None,
            },
        );
        i.show_until = Some(t0 + Duration::from_secs(60));
        let mut d = Director::new();
        run(&mut d, t0, wall(23, 0), &i, &AUTO);
        assert_eq!(d.status().world.as_deref(), Some("lakeside"));
        assert_eq!(d.weather.ctx.world.sky, Some(Sky::Hail));
        // it ends with the panel's hold, not 600 s after the first frame
        run(&mut d, t0 + Duration::from_secs(61), wall(23, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "night");
    }

    #[test]
    fn the_scene_on_screen_stays_while_the_next_world_is_built() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let mut i = inputs(1, true, None);
        run(&mut d, t0, wall(12, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "weather");
        let show = |scene: &str, world: Option<&str>| LwControl::Show {
            scene: scene.into(),
            hold_s: 600,
            world: world.map(String::from),
            sky: None,
            tod: None,
        };
        let step = |d: &mut Director, i: &LwInputs, k: u64| {
            run(
                d,
                t0 + Duration::from_millis(100 * k),
                wall(12, 0),
                i,
                &AUTO,
            );
            (d.status().scene, d.trans.is_some())
        };
        i.control = Some((1, show("fonts", None)));
        step(&mut d, &i, 1);
        // Back to the weather with a world that takes a while: the other scene stays, with no
        // dissolve and no event timers.
        d.weather.set_next_world_after("lakeside", 3);
        i.control = Some((2, show("weather", Some("lakeside"))));
        for k in 2..4 {
            assert_eq!(step(&mut d, &i, k).0, "fonts", "frame {k}");
        }
        assert_eq!(step(&mut d, &i, 4), ("weather".to_string(), true));
        assert_eq!(d.status().world.as_deref(), Some("lakeside"));
        // On the weather scene the old world stays and the dissolve starts when the new one is in.
        for k in 5..15 {
            step(&mut d, &i, k);
        }
        d.weather.set_next_world_after("tide", 3);
        i.control = Some((3, show("weather", Some("tide"))));
        for k in 15..17 {
            assert_eq!(step(&mut d, &i, k), ("weather".to_string(), false));
            assert_eq!(d.status().world.as_deref(), Some("lakeside"));
        }
        assert!(step(&mut d, &i, 17).1);
        assert_eq!(d.status().world.as_deref(), Some("tide"));
    }

    #[test]
    fn a_gallery_photo_stays_while_the_next_world_is_built() {
        use crate::models::LwGalleryRow;
        let photo = |v: u8| {
            let img = image::RgbImage::from_pixel(200, 100, image::Rgb([v, 90, 255 - v]));
            let mut out = Vec::new();
            img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
                .unwrap();
            crate::lw::image::process_gallery(&out, Default::default())
                .unwrap()
                .unwrap()
        };
        let mut i = inputs(1, true, None);
        i.settings.gallery_order = vec![LwGalleryRow::media("a"), LwGalleryRow::media("b")];
        for e in &mut i.settings.home_loop {
            e.enabled = matches!(e.scene.as_str(), "weather" | "gallery");
            e.duration_s = 5;
        }
        let images = i.data.images.0.clone();
        images.install_device("a", photo(40));
        let mut d = Director::new();
        let t0 = Instant::now();
        let step = |d: &mut Director, i: &LwInputs, ms: u64| {
            run(d, t0 + Duration::from_millis(ms), wall(12, 0), i, &AUTO).1
        };
        step(&mut d, &i, 0);
        step(&mut d, &i, 5000);
        assert_eq!(d.status().scene, "gallery");
        images.install_device("b", photo(220));
        // The next loop wants another world, which takes a while.
        i.settings.rotation.fixed_world = "lakeside".into();
        i.rev = 2;
        for ms in (5100..9900).step_by(100) {
            step(&mut d, &i, ms);
        }
        let before = step(&mut d, &i, 9900);
        d.weather.set_next_world_after("lakeside", 3);
        for ms in [10_000, 10_100] {
            let f = step(&mut d, &i, ms);
            assert_eq!(d.status().scene, "gallery", "{ms}");
            assert_eq!(f, before, "{ms}");
        }
        // The turn is over all the same, and the world comes in.
        assert_eq!(images.shown_row(), Some(Some("b".into())));
        step(&mut d, &i, 10_200);
        assert_eq!(d.status().world.as_deref(), Some("lakeside"));
    }

    #[test]
    fn a_shown_world_stays_mounted_under_a_test_card() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let mut i = inputs(1, true, None);
        run(&mut d, t0, wall(12, 0), &i, &AUTO);
        i.control = Some((
            1,
            LwControl::Show {
                scene: "weather".into(),
                hold_s: 600,
                world: Some("lakeside".into()),
                sky: None,
                tod: None,
            },
        ));
        run(&mut d, t0 + Duration::from_secs(1), wall(12, 0), &i, &AUTO);
        let card = LwMode::TestCard {
            id: crate::lw::testcards::IDS[0].into(),
            until: t0 + Duration::from_secs(3),
        };
        run(&mut d, t0 + Duration::from_secs(2), wall(12, 0), &i, &card);
        assert_eq!(d.world, "lakeside");
    }

    #[test]
    fn pause_holds_scene_loop_position_and_world() {
        use crate::models::LwRotationMode;
        let m = LwMode::Playlist(LwPlaylist::Home);
        let trace = |paused_from: Option<u64>| {
            let mut d = Director::new();
            let t0 = Instant::now();
            let mut i = inputs(1, true, None);
            i.settings.rotation.mode = LwRotationMode::RandomLoop;
            i.settings.rotation.pool = vec!["skyline".into(), "lakeside".into()];
            let mut seen = Vec::new();
            for k in 0..130u64 {
                i.paused = paused_from.is_some_and(|p| k >= p);
                run(&mut d, t0 + Duration::from_secs(k), wall(12, 0), &i, &m);
                let st = d.status();
                seen.push((st.scene, st.loop_index, d.world));
            }
            seen
        };
        let running = trace(None);
        assert!(
            running.windows(2).any(|w| w[0].1 != w[1].1),
            "the loop moves on while running"
        );
        assert!(
            running.windows(2).any(|w| w[0].2 != w[1].2),
            "the world rotates while running"
        );
        let held = trace(Some(5));
        assert!(
            held[5..].iter().all(|x| *x == held[5]),
            "scene, loop position and world stay put while paused"
        );
    }

    #[test]
    fn auto_temp_follows_pushed_unit() {
        use crate::models::LwTempUnit as U;
        assert_eq!(U::Auto.resolve(None), U::C);
        assert_eq!(U::Auto.resolve(Some(U::F)), U::F);
        assert_eq!(U::Auto.resolve(Some(U::Auto)), U::C);
        assert_eq!(U::C.resolve(Some(U::F)), U::C);
        assert_eq!(U::F.resolve(None), U::F);
    }

    #[test]
    fn status_reports_percentiles() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let i = inputs(1, true, None);
        for k in 0..10 {
            run(
                &mut d,
                t0 + Duration::from_millis(40 * k),
                wall(12, 0),
                &i,
                &AUTO,
            );
        }
        let s = d.status();
        assert!(s.render_us_p99 >= s.render_us_p50 && s.render_us_p99 > 0);
        assert_eq!(s.playlist, "lw-auto");
    }

    fn with_data(snap: &crate::lw::data::LwSnapshot, at: Instant) -> LwInputs {
        let mut d = crate::lw::data::LwData::default();
        d.apply(snap, at, true);
        let mut i = inputs(2, true, None);
        i.data = Arc::new(d);
        i
    }

    fn alarm() -> crate::lw::data::LwSnapshot {
        crate::lw::data::LwSnapshot {
            house: Some(Some(crate::lw::data::LwHouse {
                alarm: Some("triggered".into()),
                ..Default::default()
            })),
            ..Default::default()
        }
    }

    #[test]
    fn p0_takes_over_cuts_in_and_is_40_percent_under_night() {
        let mut d = Director::new();
        let t0 = Instant::now();
        let idle = inputs(1, true, None);
        run(&mut d, t0, wall(23, 0), &idle, &AUTO);
        assert_eq!(d.status().scene, "night");
        let i = with_data(&alarm(), t0);
        let (o, _) = run(
            &mut d,
            t0 + Duration::from_millis(100),
            wall(23, 0),
            &i,
            &AUTO,
        );
        let s = d.status();
        assert_eq!(
            (s.scene.as_str(), s.p0.clone()),
            ("alert", vec!["alarm".to_string()])
        );
        assert!(
            (o.brightness_scale - 0.4).abs() < 1e-6,
            "{}",
            o.brightness_scale
        );
        let strip = o.strip.unwrap();
        assert!(strip.iter().all(|c| c[0] > 0 && c[1] == strip[0][1]));
        // Cleared: back to Night.
        let (_, _) = run(
            &mut d,
            t0 + Duration::from_millis(300),
            wall(23, 0),
            &idle,
            &AUTO,
        );
        assert_eq!(d.status().scene, "night");
        // Day: full brightness.
        let mut d = Director::new();
        let (o, _) = run(&mut d, t0, wall(12, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "alert");
        assert_eq!(o.brightness_scale, 1.0);
    }

    #[test]
    fn washer_runs_the_laundry_loop_and_pin_disables_it() {
        use crate::lw::data::{LwSnapshot, LwWasher};
        let snap = LwSnapshot {
            washer: Some(Some(LwWasher {
                state: Some("running".into()),
                program: Some("Cottons Medium".into()),
                elapsed_s: Some(600.0),
                total_min: Some(35.0),
                time_remaining_min: Some(25.0),
            })),
            ..Default::default()
        };
        let t0 = Instant::now();
        let i = with_data(&snap, t0);
        let mut d = Director::new();
        let (o, f) = run(&mut d, t0, wall(12, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "washer");
        assert_eq!(d.status().washer.as_deref(), Some("running"));
        assert!(f.px.iter().any(|p| *p != [0; 3]));
        assert!(o.strip.is_some());
        run(&mut d, t0 + Duration::from_secs(35), wall(12, 0), &i, &AUTO);
        assert_eq!(d.status().scene, "weather");
        let mut d = Director::new();
        let home = LwMode::Playlist(LwPlaylist::Home);
        run(&mut d, t0, wall(12, 0), &i, &home);
        assert_eq!(d.status().scene, "weather");
        let mut d = Director::new();
        let l = LwMode::Playlist(LwPlaylist::Laundry);
        run(&mut d, t0, wall(12, 0), &i, &l);
        assert_eq!(d.status().scene, "washer");
        assert_eq!(d.status().playlist, "lw-laundry");
    }

    #[test]
    fn night_p1_draws_corner_icon_and_one_amber_led() {
        use crate::lw::data::{LwGarage, LwHouse, LwSnapshot};
        let snap = LwSnapshot {
            house: Some(Some(LwHouse {
                garage: vec![LwGarage {
                    label: "Garage".into(),
                    open: Some(true),
                    since: Some("2026-01-01T00:00:00Z".into()),
                }],
                ..Default::default()
            })),
            ..Default::default()
        };
        let t0 = Instant::now();
        let quiet = inputs(1, true, None);
        let i = with_data(&snap, t0);
        let night = LwMode::Playlist(LwPlaylist::Night);
        let (_, a) = run(&mut Director::new(), t0, wall(23, 0), &quiet, &night);
        let (o, b) = run(&mut Director::new(), t0, wall(23, 0), &i, &night);
        let x = crate::lw::gfx::canvas::W - 8 + 2;
        let idx = 3 * crate::lw::gfx::canvas::W + x;
        assert_eq!(a.px[idx], [0; 3]);
        assert_ne!(b.px[idx], [0; 3]);
        let strip = o.strip.unwrap();
        assert_ne!(strip[0], [0; 3]);
        assert!(strip[1..].iter().all(|c| *c == [0; 3]));
    }

    #[test]
    fn unrelated_patch_keeps_data_scene_and_t0() {
        use crate::lw::data::{LwData, LwDryer, LwHouse, LwSnapshot};
        let t0 = Instant::now();
        let snap = |dryer_since: Option<&str>, alarm: &str| LwSnapshot {
            dryer: Some(Some(LwDryer {
                running: Some(true),
                since: dryer_since.map(String::from),
            })),
            house: Some(Some(LwHouse {
                alarm: Some(alarm.into()),
                ..LwHouse::default()
            })),
            ..LwSnapshot::default()
        };
        let inp = |s: &LwSnapshot, rev: u64, at: Instant| {
            let mut data = LwData::default();
            data.apply(s, at, true);
            let mut i = inputs(rev, true, None);
            i.data = Arc::new(data);
            i
        };
        let m = LwMode::Playlist(LwPlaylist::Laundry);
        let ptr = |d: &Director| {
            let s = d.data_scene.as_ref().unwrap();
            (s.scene.as_ref() as *const dyn Scene as *const u8, s.t0)
        };
        let mut d = Director::new();
        let a = snap(None, "disarmed");
        run(&mut d, t0, wall(12, 0), &inp(&a, 1, t0), &m);
        assert_eq!(d.data_scene.as_ref().unwrap().id, "dryer");
        let (p1, st0) = ptr(&d);
        // Unrelated block changed: same scene object, same start time.
        let b = snap(None, "armed_home");
        let t1 = t0 + Duration::from_secs(5);
        run(&mut d, t1, wall(12, 0), &inp(&b, 2, t1), &m);
        let (p2, t2) = ptr(&d);
        assert_eq!((p1, st0), (p2, t2));
        assert_eq!(d.data_scene.as_ref().unwrap().rev, 2);
        // Its own block changed: rebuilt, but the start time is kept.
        let c = snap(Some("2026-12-17T12:00:00Z"), "armed_home");
        let t3 = t0 + Duration::from_secs(8);
        run(&mut d, t3, wall(12, 0), &inp(&c, 3, t3), &m);
        let (p3, t4) = ptr(&d);
        assert_ne!(p2, p3);
        assert_eq!(st0, t4);
    }

    #[test]
    fn p0_takeover_wins_over_test_card() {
        use crate::lw::data::{LwData, LwHouse, LwSnapshot};
        let t0 = Instant::now();
        let mut data = LwData::default();
        data.apply(
            &LwSnapshot {
                house: Some(Some(LwHouse {
                    alarm: Some("triggered".into()),
                    ..LwHouse::default()
                })),
                ..LwSnapshot::default()
            },
            t0,
            true,
        );
        let mut i = inputs(1, true, None);
        i.data = Arc::new(data);
        let m = LwMode::TestCard {
            id: "seam".into(),
            until: t0 + Duration::from_secs(10),
        };
        let mut d = Director::new();
        run(&mut d, t0, wall(12, 0), &i, &m);
        assert_eq!(d.status().scene, "alert");
    }
}
