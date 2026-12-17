//! Director: chooses scenes, owns render state, applies night scale and control requests.

use super::data::days_from_civil;
use super::ephem;
use super::gfx::canvas::Canvas;
use super::gfx::color::{FloorMemo, Rgb};
use super::gfx::font::{ClockCfg, Colon};
use super::m;
use super::rng::OsPool;
use super::rotation::Rotation;
use super::scenes::almanac::AlmanacView;
use super::scenes::night::NightClock;
use super::scenes::weather::{Weather, WeatherCtx};
use super::scenes::{self, render_frame, FrameCtx, Scene, SceneInput};
use super::world::{world_events, Tod, WORLD_IDS};
use super::{testcards, LwControl, LwInputs, LwMode, LwOut, LwPlaylist, LwStatus, Wall};
use crate::models::{LwClock, LwColon, LwRotation};
use crate::render::{Frame, STRIP_LEDS};
use std::time::{Duration, Instant};

/// Minimum time between real renders (about 30 fps); frames in between reuse the last one.
const MIN_FRAME: Duration = Duration::from_millis(33);
const MAX_DT: f64 = 0.1;
const WEATHER_S: u64 = 20;
const ALMANAC_S: u64 = 10;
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
}

impl Sel {
    fn id(&self) -> &str {
        match self {
            Sel::Weather => "weather",
            Sel::Almanac => "almanac",
            Sel::Night => "night",
            Sel::Fonts => "fonts",
            Sel::Card(c) => c,
        }
    }
    fn from_id(id: &str) -> Option<Sel> {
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
    weather: Weather,
    alm: Option<(u64, Box<dyn Scene>)>,
    alm_supported: bool,
    /// Scene clock, advanced by clamped real dt.
    t: f64,
    last_now: Option<Instant>,
    sel: Option<Sel>,
    sel_t0: f64,
    rot_start: Option<Instant>,
    seq_seen: Option<u64>,
    over: Option<(Sel, Instant)>,
    trans: Option<Trans>,
    last_fb: Vec<u8>,
    tmp: Vec<u8>,
    cache: Option<Cache>,
    ring: Vec<u32>,
    ring_pos: usize,
    status: LwStatus,
    rot: Rotation,
    rot_cfg: Option<LwRotation>,
    /// World chosen by the rotation (kept between boundaries).
    rot_world: &'static str,
    /// World mounted in the weather scene.
    world: &'static str,
    /// `Show { world }` for the length of the hold.
    over_world: Option<&'static str>,
    loop_idx: Option<u64>,
    /// A Home loop began (or the rotation settings changed) and no pick was made yet.
    new_loop: bool,
    seen_rev: Option<u64>,
    force: Option<&'static str>,
    trig_n: Option<u64>,
    paused_ctl: bool,
    /// Scene time spent off the weather scene, handed to its scheduler as a pause.
    away: f64,
}

fn clock_cfg(c: &LwClock) -> ClockCfg {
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
fn scene_inputs(
    inp: &LwInputs,
    wall: &Wall,
    now: Instant,
) -> (WeatherCtx, Option<AlmanacView>, NightClock) {
    let cfg = clock_cfg(&inp.settings.clock);
    let site = site_of(inp, now);
    let tod = site.map_or_else(
        || tod_from_hour(wall.local.hour),
        |s| ephem::tod_from_el(ephem::sun_el(wall.utc_s, s.lat, s.lon)),
    );
    let unit = inp.settings.temp_unit.resolve(inp.data.units(now));
    let ov = inp.data.overlay(now, wall.utc_s, unit, wall.local);
    let hi = ov.hi_lo.map(|h| h.0);
    let weather = WeatherCtx {
        world: inp.data.world_in(now, wall.utc_s, tod),
        clock: cfg,
        ov: Some(ov),
        ..WeatherCtx::default()
    };
    let almanac = site.map(|s| AlmanacView::compute(wall.utc_s, tz_offset_s(wall), s.lat, s.lon));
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

fn hhmm(s: &str) -> Option<u32> {
    let (h, m) = s.split_once(':')?;
    Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
}

fn in_night_window(inp: &LwInputs, wall: &Wall) -> bool {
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
            weather: Weather::new(WeatherCtx::default()),
            alm: None,
            alm_supported: scenes::make("almanac", SceneInput::Almanac(AlmanacView::reference()))
                .is_some(),
            t: 0.0,
            last_now: None,
            sel: None,
            sel_t0: 0.0,
            rot_start: None,
            seq_seen: None,
            over: None,
            trans: None,
            last_fb: Vec::new(),
            tmp: Vec::new(),
            cache: None,
            ring: Vec::with_capacity(RING),
            ring_pos: 0,
            status: LwStatus::default(),
            rot: Rotation::new(),
            rot_cfg: None,
            rot_world: "skyline",
            world: "skyline",
            over_world: None,
            loop_idx: None,
            new_loop: false,
            seen_rev: None,
            force: None,
            trig_n: None,
            paused_ctl: false,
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

    fn apply_control(&mut self, inp: &LwInputs, now: Instant, alm_ok: bool) -> bool {
        let Some((seq, ctl)) = &inp.control else {
            return false;
        };
        if self.seq_seen == Some(*seq) {
            return false;
        }
        let first = self.seq_seen.is_none();
        self.seq_seen = Some(*seq);
        if first {
            // A request left over from before this Director existed is not replayed.
            return false;
        }
        match ctl {
            LwControl::NextScene => {
                if alm_ok {
                    let cur = self.sel.clone();
                    let rs = self.rot_start.unwrap_or(now);
                    self.rot_start = Some(match cur {
                        Some(Sel::Weather) => now - Duration::from_secs(WEATHER_S),
                        Some(Sel::Almanac) => now,
                        _ => rs,
                    });
                }
            }
            LwControl::Show {
                scene,
                hold_s,
                world,
            } => {
                if let Some(s) = Sel::from_id(scene).filter(|s| *s != Sel::Almanac || alm_ok) {
                    self.over_world = world
                        .as_deref()
                        .filter(|_| s == Sel::Weather)
                        .and_then(static_world);
                    self.over = Some((s, now + Duration::from_secs(u64::from(*hold_s))));
                }
            }
            LwControl::Release => {
                self.over = None;
                self.over_world = None;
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
            LwControl::PauseEvents { on } => self.paused_ctl = *on,
            // Test cards arrive through `LwMode::TestCard`.
            LwControl::TestCard { .. } => {}
        }
        true
    }

    fn rotation(&mut self, now: Instant, alm_ok: bool) -> Sel {
        let rs = *self.rot_start.get_or_insert(now);
        let cyc = WEATHER_S + ALMANAC_S;
        let secs = now.saturating_duration_since(rs).as_secs();
        if self.loop_idx != Some(secs / cyc) {
            self.loop_idx = Some(secs / cyc);
            self.new_loop = true;
        }
        if !alm_ok {
            return Sel::Weather;
        }
        let pos = secs % cyc;
        if pos < WEATHER_S {
            Sel::Weather
        } else {
            Sel::Almanac
        }
    }

    fn choose(
        &mut self,
        now: Instant,
        inp: &LwInputs,
        wall: &Wall,
        mode: &LwMode,
        alm_ok: bool,
    ) -> Sel {
        if let LwMode::TestCard { id, until } = mode {
            if now < *until && testcards::is_card(id) {
                self.rot_start = None;
                self.loop_idx = None;
                return Sel::Card(id.clone());
            }
        }
        if let Some((s, until)) = &self.over {
            if now < *until {
                self.rot_start = None;
                self.loop_idx = None;
                return s.clone();
            }
            self.over = None;
            self.over_world = None;
        }
        let pl = match mode {
            LwMode::Playlist(p) => *p,
            LwMode::TestCard { .. } => LwPlaylist::Auto,
        };
        let night = match pl {
            LwPlaylist::Night => true,
            LwPlaylist::Home => false,
            LwPlaylist::Auto => inp.data.night_force(now) || in_night_window(inp, wall),
        };
        if night {
            self.rot_start = None;
            self.loop_idx = None;
            Sel::Night
        } else {
            self.rotation(now, alm_ok)
        }
    }

    pub fn render(
        &mut self,
        now: Instant,
        wall: Wall,
        inputs: &LwInputs,
        mode: &LwMode,
        out: &mut Frame,
    ) -> LwOut {
        let (wctx, aview, nclock) = scene_inputs(inputs, &wall, now);
        let alm_ok = self.alm_supported && aview.is_some();
        let ctl = self.apply_control(inputs, now, alm_ok);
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
        self.last_now = Some(now);
        self.t += dt;
        if self.seen_rev != Some(inputs.rev) {
            self.seen_rev = Some(inputs.rev);
            if self.rot_cfg.as_ref() != Some(&inputs.settings.rotation) {
                self.rot_cfg = Some(inputs.settings.rotation.clone());
                self.new_loop = true;
            }
        }
        let sel = self.choose(now, inputs, &wall, mode, alm_ok);
        self.update_world(&sel, inputs, &wall, now);
        if self.sel.as_ref() != Some(&sel) {
            self.switch(&sel);
        }
        let (strip, scale) = self.draw(&sel, dt, inputs, wctx, aview, nclock);
        let scale = self.blend(scale);
        self.last_fb.clone_from(&self.cv.fb);
        for (d, s) in out.px.iter_mut().zip(self.cv.fb.as_chunks::<3>().0) {
            *d = *s;
        }
        let mut cells = [[0u8; 3]; STRIP_LEDS];
        for (d, s) in cells.iter_mut().zip(&strip) {
            *d = *s;
        }
        let lw = LwOut {
            strip: Some(cells),
            brightness_scale: scale as f32,
        };
        self.status.scene = sel.id().to_string();
        self.status.world = match sel {
            Sel::Weather => Some(self.world.into()),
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

    /// Picks the rotation's world at a Home loop boundary and mounts the world to show.
    fn update_world(&mut self, sel: &Sel, inp: &LwInputs, wall: &Wall, now: Instant) {
        if self.new_loop && matches!(sel, Sel::Weather | Sel::Almanac) {
            self.new_loop = false;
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
        let want = self
            .over_world
            .filter(|_| *sel == Sel::Weather)
            .unwrap_or(self.rot_world);
        if want != self.world {
            self.world = want;
            self.weather.set_world(want);
            self.force = None;
            self.away = 0.0;
            // Weather to weather has no scene change to dissolve with.
            if *sel == Sel::Weather && self.sel == Some(Sel::Weather) {
                self.start_dissolve();
            }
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
        if self.last_fb.is_empty() || matches!(new, Sel::Card(_)) {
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

    /// Renders `sel` into the canvas (after lint and floor); returns the strip and panel scale (<= 1).
    fn draw(
        &mut self,
        sel: &Sel,
        dt: f64,
        inp: &LwInputs,
        wctx: WeatherCtx,
        aview: Option<AlmanacView>,
        nclock: NightClock,
    ) -> (Vec<Rgb>, f64) {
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
            // Dissolves and a user pause freeze the scheduler.
            paused: self.paused_ctl || self.trans.is_some(),
            force: self.force,
            trigger: self.trig_n,
            ..wctx
        };
        let sc: &mut dyn Scene = match (sel, &mut other, &mut self.alm) {
            (Sel::Almanac, _, Some((_, a))) => a.as_mut(),
            (_, Some(o), _) => o.as_mut(),
            _ => &mut self.weather,
        };
        let bright = sc.flags().bright;
        let floor = if *sel == Sel::Night {
            inp.settings.floor.night
        } else {
            inp.settings.floor.day
        };
        let mut strip = render_frame(sc, &mut self.cv, &mut fc, floor, &mut self.memo);
        if *sel == Sel::Night {
            strip = zero();
        }
        // The scale only ever dims: Night and the night card never exceed the user's brightness.
        let scale = night_scale.unwrap_or(bright).clamp(0.0, 1.0);
        (strip, scale)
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
        }
    }

    fn run(d: &mut Director, t: Instant, w: Wall, i: &LwInputs, m: &LwMode) -> (LwOut, Frame) {
        let mut f = Frame::blank();
        let o = d.render(t, w, i, m, &mut f);
        (o, f)
    }

    const AUTO: LwMode = LwMode::Playlist(LwPlaylist::Auto);

    #[test]
    fn night_window_wraps_midnight() {
        let i = inputs(1, true, None);
        assert!(in_night_window(&i, &wall(23, 0)));
        assert!(in_night_window(&i, &wall(6, 59)));
        assert!(!in_night_window(&i, &wall(7, 0)));
        assert!(!in_night_window(&i, &wall(21, 29)));
        assert!(in_night_window(&i, &wall(21, 30)));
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
    fn show_world_overrides_then_releases_and_dissolves() {
        let mut d = Director::new();
        let t0 = Instant::now();
        run(&mut d, t0, wall(12, 0), &ctl(1, LwControl::Release), &AUTO);
        assert_eq!(d.world, "skyline");
        let show = LwControl::Show {
            scene: "weather".into(),
            hold_s: 30,
            world: Some("lakeside".into()),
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
    fn trigger_and_pause_reach_the_scheduler() {
        let mut d = Director::new();
        let t0 = Instant::now();
        run(&mut d, t0, wall(12, 0), &ctl(1, LwControl::Release), &AUTO);
        let mut t = t0;
        let mut step = |d: &mut Director, seq, c: Option<LwControl>| {
            t += Duration::from_millis(100);
            let i = inputs(1, true, c.map(|c| (seq, c)));
            run(d, t, wall(12, 0), &i, &AUTO);
        };
        step(&mut d, 2, Some(LwControl::PauseEvents { on: true }));
        assert!(d.paused_ctl);
        step(&mut d, 3, Some(LwControl::PauseEvents { on: false }));
        assert!(!d.paused_ctl);
        step(
            &mut d,
            4,
            Some(LwControl::TriggerEvent { id: String::new() }),
        );
        for _ in 0..5 {
            step(&mut d, 4, None);
        }
        assert!(d.status().event.is_some(), "random trigger starts an event");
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
}
