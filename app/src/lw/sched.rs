//! Scheduler (design §9): P2 playlist choice, P0/P1 interrupts, loops, strip override.
//! Pure: time is injected; no I/O. Owned by the Director (one `Sched` per Director).
//!  - P2 playlist: Ride (stub, never) > Laundry (washer not Idle, dryer running, or done-hold 30 min;
//!    the done-hold alone does not leave Night, it shows as the P1 corner icon) > Night (window or
//!    `night_force`) > Home. A pinned `lw-<name>` disables P2 switching.
//!  - Home loop: Weather 20, Almanac 10, Calendar 12, Energy 12, Gallery 20, then conditional
//!    Printer 12 (any job state, DONE and FAILED cards included), Vacuum 12 (out cleaning, or the dock
//!    emptying or washing; docked and charging alone do not count), Air / digest 10 s each; missing/stale blocks are skipped. Now playing (15 s) follows Weather and Energy
//!    while a player is playing. Laundry loop: washer/dryer/split 30 s, Weather 10 s.
//!  - P0 takeover preempts everything (Night: `bright_k` 0.4). P1 banner 8 s every 60 s; Night:
//!    corner icon + one amber strip LED at 5%; Ride: none. P3: `insert_next` hook (music start).
//!  - Events pause during takeover and banner (`Plan::pause_events`).

use super::data::{parse_rfc3339, LwData};
use super::director::{clock_cfg, in_night_window};
use super::energy_hist::EnergyHist;
use super::gfx::canvas::{strip_color, STRIPN};
use super::gfx::color::{p, scl, Rgb};
use super::gfx::font::FontId;
use super::gfx::text::clean;
use super::scenes::air::AirView;
use super::scenes::alert::{AlertKind, AlertView};
use super::scenes::banner::{fit, BannerKind, BannerView, SHOW_S};
use super::scenes::calendar::CalendarView;
use super::scenes::digest::DigestView;
use super::scenes::dryer::DryerView;
use super::scenes::gallery::GalleryView;
use super::scenes::printer::PrinterView;
use super::scenes::vacuum::VacuumView;
use super::scenes::washer::{WasherRaw, WasherSm, WasherView};
use super::{LwInputs, LwMode, LwPlaylist, Wall};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A P1 banner repeats this often while its condition holds.
pub const BANNER_PERIOD: Duration = Duration::from_secs(60);
/// Garage doors open longer than this raise P1.
const GARAGE_OPEN_S: f64 = 600.0;
/// Calendar events starting within this raise P1.
const EVENT_SOON_S: f64 = 600.0;
/// Panel brightness factor of a P0 takeover under Night.
pub const NIGHT_P0_K: f32 = 0.4;
/// Amber strip LED level under Night with a P1 alert.
const NIGHT_LED_K: f64 = 0.05;
/// LEDs lit at each end for a P1 banner.
const P1_END_LEDS: usize = 6;

const WEATHER_S: u64 = 20;
const ALMANAC_S: u64 = 10;
const CALENDAR_S: u64 = 12;
const ENERGY_S: u64 = 12;
const COND_S: u64 = 10;
const NOWPLAYING_S: u64 = 15;
const GALLERY_S: u64 = 20;
const PRINTER_S: u64 = 12;
const VACUUM_S: u64 = 12;
const LAUNDRY_S: u64 = 30;
const LAUNDRY_WEATHER_S: u64 = 10;
const P3_S: u64 = 10;

/// Washer state as the scheduler sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WasherState {
    #[default]
    Idle,
    Detecting,
    Running,
    /// Finished; held for 30 minutes.
    Done,
}

impl WasherState {
    fn name(self) -> &'static str {
        match self {
            WasherState::Idle => "idle",
            WasherState::Detecting => "detecting",
            WasherState::Running => "running",
            WasherState::Done => "done",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum P0Kind {
    Alarm,
    Leak,
    Battery,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum P1Kind {
    Garage,
    Window,
    Event,
    LaundryDone,
}

impl P0Kind {
    fn name(self) -> &'static str {
        match self {
            P0Kind::Alarm => "alarm",
            P0Kind::Leak => "leak",
            P0Kind::Battery => "battery",
        }
    }
}

impl P1Kind {
    fn name(self) -> &'static str {
        match self {
            P1Kind::Garage => "garage",
            P1Kind::Window => "window",
            P1Kind::Event => "event",
            P1Kind::LaundryDone => "laundry",
        }
    }
}

/// An active interrupt. `since` is when the condition started when known (garage `since`, event
/// start); `None` lets the scheduler stamp first-seen.
#[derive(Clone, PartialEq, Debug)]
pub enum Alert {
    P0 {
        kind: P0Kind,
        since: Option<Instant>,
    },
    P1 {
        kind: P1Kind,
        label: String,
        since: Option<Instant>,
    },
}

/// `P0` leak alerts carry the leak label in `Alert::P1`-style; this keeps the P0 label.
fn p0_label(d: &LwData, now: Instant, kind: P0Kind, idx: usize) -> String {
    if kind != P0Kind::Leak {
        return String::new();
    }
    d.house(now)
        .and_then(|h| {
            h.leaks
                .iter()
                .filter(|l| l.wet == Some(true))
                .nth(idx)
                .map(|l| clean(&l.label).unwrap_or_default())
        })
        .unwrap_or_default()
}

fn ago(now: Instant, secs: f64) -> Instant {
    now.checked_sub(Duration::from_secs_f64(secs.clamp(0.0, 1.0e7)))
        .unwrap_or(now)
}

/// Every active alert from fresh data (stale blocks yield none), P0 first.
/// P0: alarm `triggered`; any leak `wet`; `on_battery_any` or a UPS on battery. P1: garage open
/// more than 10 min (an unknown `since` is emitted with `None`: the scheduler ages it from
/// first-seen); a window open while `hvac_running`; a calendar event starting within 10 min;
/// laundry done.
pub fn alerts(d: &LwData, now: Instant, wall: &Wall, washer: &WasherState) -> Vec<Alert> {
    let mut v = Vec::new();
    let house = d.house(now);
    if house.is_some_and(|h| {
        h.alarm
            .as_deref()
            .is_some_and(|a| a.trim().eq_ignore_ascii_case("triggered"))
    }) {
        v.push(Alert::P0 {
            kind: P0Kind::Alarm,
            since: None,
        });
    }
    if let Some(h) = house {
        // The label travels in `p0_label`; one entry per wet sensor keeps keys distinct.
        for _ in h.leaks.iter().filter(|l| l.wet == Some(true)) {
            v.push(Alert::P0 {
                kind: P0Kind::Leak,
                since: None,
            });
        }
    }
    if d.energy(now).is_some_and(|e| {
        e.on_battery_any == Some(true) || e.ups.iter().any(|u| u.on_battery == Some(true))
    }) {
        v.push(Alert::P0 {
            kind: P0Kind::Battery,
            since: None,
        });
    }
    if let Some(h) = house {
        for g in h.garage.iter().filter(|g| g.open == Some(true)) {
            let label = clean(&g.label).unwrap_or_else(|| "Garage".to_string());
            match g.since.as_deref().and_then(parse_rfc3339) {
                Some(s) => {
                    let open = (wall.utc_s - s as f64).max(0.0);
                    if open > GARAGE_OPEN_S {
                        v.push(Alert::P1 {
                            kind: P1Kind::Garage,
                            label,
                            since: Some(ago(now, open)),
                        });
                    }
                }
                None => v.push(Alert::P1 {
                    kind: P1Kind::Garage,
                    label,
                    since: None,
                }),
            }
        }
        if h.hvac_running == Some(true) {
            let open: Vec<_> = h.windows.iter().filter(|w| w.open == Some(true)).collect();
            if let Some(w) = open.first() {
                let mut label = clean(&w.label).unwrap_or_else(|| "Window".to_string());
                if open.len() > 1 {
                    label = format!("{label} +{}", open.len() - 1);
                }
                v.push(Alert::P1 {
                    kind: P1Kind::Window,
                    label,
                    since: None,
                });
            }
        }
    }
    if let Some(c) = d.calendar(now) {
        let soon = c.events.iter().find_map(|e| {
            if e.all_day {
                return None;
            }
            let s = super::data::parse_event_time(&e.start)? as f64 - wall.utc_s;
            (s > 0.0 && s <= EVENT_SOON_S).then_some((e, s))
        });
        if let Some((e, s)) = soon {
            v.push(Alert::P1 {
                kind: P1Kind::Event,
                label: clean(&e.title).unwrap_or_else(|| "Event".to_string()),
                since: Some(now + Duration::from_secs_f64(s)),
            });
        }
    }
    if *washer == WasherState::Done {
        v.push(Alert::P1 {
            kind: P1Kind::LaundryDone,
            label: "Laundry".into(),
            since: None,
        });
    }
    v
}

pub fn p0_view(kind: P0Kind, label: &str, since_s: f64) -> AlertView {
    let mut v = AlertView::from_ref(match kind {
        P0Kind::Alarm => 0,
        P0Kind::Leak => 1,
        P0Kind::Battery => 2,
    });
    v.kind = match kind {
        P0Kind::Alarm => AlertKind::Alarm,
        P0Kind::Leak => AlertKind::Leak,
        P0Kind::Battery => AlertKind::Battery,
    };
    if kind == P0Kind::Leak {
        v.line_b = if label.is_empty() {
            "detected".into()
        } else {
            label.to_string()
        };
    }
    v.since_s = since_s;
    // Cut once here; render's fit then passes in one measure.
    v.line_a = fit(FontId::Glyph, &v.line_a, 60);
    v.line_b = fit(FontId::Glyph, &v.line_b, 60);
    v
}

pub fn p1_view(kind: P1Kind, label: &str, detail: &str) -> BannerView {
    let mut v = BannerView::from_ref();
    v.kind = match kind {
        P1Kind::Garage => BannerKind::Garage,
        P1Kind::Window => BannerKind::Window,
        P1Kind::Event => BannerKind::Event,
        P1Kind::LaundryDone => BannerKind::Laundry,
    };
    // 12 px text scrolls in its column (never truncated); ASCII is cut as before.
    let w = |s: &str| super::gfx::wide::needs_wide(s);
    v.label = if w(label) {
        label.into()
    } else {
        fit(FontId::Glyph, label, 44)
    };
    v.detail = if w(detail) {
        detail.into()
    } else {
        fit(FontId::Glyph, detail, 50)
    };
    v.dur = SHOW_S;
    v
}

/// Base scene selection for this frame.
#[derive(Clone, PartialEq, Debug)]
pub struct Sel {
    /// A registry id (`scenes::IDS`) or `world`.
    pub scene: &'static str,
    pub world: Option<String>,
    /// Scene time (`FrameCtx::t`) at which this scene was entered.
    pub t0: f64,
}

/// What the strip should do beyond the scene's own `strip()`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StripOverride {
    #[default]
    None,
    /// P0: whole strip Danger, 1 Hz pulse.
    P0Pulse,
    /// P1: the 6 end LEDs Warn.
    P1Ends,
    /// Night + P1: one amber LED at 5%.
    NightLed,
}

/// 1 Hz pulse of the P0 strip, `t` seconds since the takeover began (0.3..1.0).
pub fn pulse_k(t: f64) -> f64 {
    0.3 + 0.7 * (0.5 + 0.5 * (t * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2).sin())
}

/// Applies `o` to the scene's strip. `t` is seconds since the takeover began.
pub fn apply_strip(o: StripOverride, strip: &mut Vec<Rgb>, t: f64) {
    match o {
        StripOverride::None => {}
        StripOverride::P0Pulse => *strip = strip_color(p::DANGER, pulse_k(t)),
        StripOverride::P1Ends => {
            strip.resize(STRIPN, [0; 3]);
            for i in (0..P1_END_LEDS).chain(STRIPN - P1_END_LEDS..STRIPN) {
                strip[i] = scl(p::WARN, 1.0);
            }
        }
        StripOverride::NightLed => {
            strip.resize(STRIPN, [0; 3]);
            strip[0] = scl(p::WARN, NIGHT_LED_K);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub base: Sel,
    /// P1 banner slid over the base.
    pub overlay: Option<BannerView>,
    /// Bumped whenever a new banner starts; the Director stamps `t0` when it changes.
    pub overlay_gen: u64,
    /// P0 takeover (replaces the base).
    pub takeover: Option<AlertView>,
    /// Bumped whenever a new takeover starts.
    pub takeover_gen: u64,
    pub strip: StripOverride,
    /// Multiplies panel brightness (P0 under Night: 0.4).
    pub bright_k: f32,
    /// World events pause while a takeover or banner shows.
    pub pause_events: bool,
    /// Night with a P1 alert: draw the corner icon.
    pub corner: Option<P1Kind>,
    /// A loop wrapped (or started) this tick: the world may be re-picked.
    pub loop_start: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopKind {
    Home,
    Laundry,
}

#[derive(Clone)]
struct Slot {
    id: &'static str,
    secs: u64,
    ord: u8,
}

struct Cur {
    /// A P3 insert: lasts `P3_S` whatever the loop has.
    p3: bool,
    id: &'static str,
    ord: u8,
    start: Instant,
}

struct Banner {
    start: Instant,
    view: BannerView,
}

struct Takeover {
    key: String,
    view: AlertView,
}

pub struct Sched {
    pub washer: WasherSm,
    /// Scene clock, set by the Director before `tick` (washer done animation uses it).
    pub t: f64,
    /// The Almanac exists (site known and scene supported).
    pub alm_ok: bool,
    /// Energy sparkline ring, fed once a second.
    pub hist: EnergyHist,
    wview: Option<WasherView>,
    wstate: WasherState,
    origin: Option<Instant>,
    kind: Option<LoopKind>,
    cur: Option<Cur>,
    loop_n: u64,
    skip: bool,
    p3: Option<&'static str>,
    /// A player was playing at the last tick (music start raises P3).
    music: bool,
    /// Revision of the gallery image at the last tick (a new one raises P3).
    gal_rev: Option<u64>,
    /// The printer was printing at the last tick (starting a print raises P3).
    printing: bool,
    hist_at: Option<Instant>,
    seen: HashMap<String, Instant>,
    banner: Option<Banner>,
    next_banner: Option<Instant>,
    banner_n: usize,
    overlay_gen: u64,
    tk: Option<Takeover>,
    takeover_gen: u64,
    p0: Vec<&'static str>,
    p1: Vec<&'static str>,
    /// Resolved alerts, refreshed on a data rev or once a second.
    acts: Vec<Act>,
    acts_key: Option<(u64, u64, WasherState)>,
    slots_cache: Option<(SlotKey, Vec<Slot>)>,
}

type SlotKey = (u64, u64, bool, bool, WasherState, bool);

impl Default for Sched {
    fn default() -> Self {
        Self::new()
    }
}

struct Act {
    alert: Alert,
    key: String,
    since: Instant,
    label: String,
}

impl Sched {
    pub fn new() -> Self {
        Sched {
            washer: WasherSm::new(),
            t: 0.0,
            alm_ok: false,
            hist: EnergyHist::new(),
            wview: None,
            wstate: WasherState::Idle,
            origin: None,
            kind: None,
            cur: None,
            loop_n: 0,
            skip: false,
            p3: None,
            music: false,
            gal_rev: None,
            printing: false,
            hist_at: None,
            seen: HashMap::new(),
            banner: None,
            next_banner: None,
            banner_n: 0,
            overlay_gen: 0,
            tk: None,
            takeover_gen: 0,
            p0: Vec::new(),
            p1: Vec::new(),
            acts: Vec::new(),
            acts_key: None,
            slots_cache: None,
        }
    }

    /// Live washer view for the washer/dryer scenes (None when idle).
    pub fn washer_view(&self) -> Option<&WasherView> {
        self.wview.as_ref()
    }

    pub fn washer_state(&self) -> WasherState {
        self.wstate
    }

    /// Names for the status block: washer state, active P0 kinds, active P1 kinds.
    pub fn status(&self) -> (&'static str, Vec<String>, Vec<String>) {
        (
            self.wstate.name(),
            self.p0.iter().map(|s| s.to_string()).collect(),
            self.p1.iter().map(|s| s.to_string()).collect(),
        )
    }

    /// P3 hook: shows `scene` for 10 s as the next Home scene.
    pub fn insert_next(&mut self, scene: &'static str) {
        self.p3 = Some(scene);
    }

    /// Ends the current loop slot (`next_scene`); a loop of one scene ignores it.
    pub fn next(&mut self) {
        self.skip = true;
    }

    /// Forgets the loop position (a hold or a card ended it); the next loop starts at its first scene.
    pub fn reset_loop(&mut self) {
        self.kind = None;
        self.cur = None;
        self.skip = false;
    }

    /// Whether `id` can be built from the current data (for `show` and the loops).
    pub fn available(&self, id: &str, now: Instant, wall: &Wall, inp: &LwInputs) -> bool {
        let d = &inp.data;
        match id {
            "washer" => self.wview.is_some(),
            "dryer" => DryerView::from_data(
                d,
                now,
                wall,
                inp.settings.dryer_typical_min,
                self.wview.clone(),
            )
            .is_some(),
            "calendar" => CalendarView::from_data(d, now, wall).is_some(),
            "air" => AirView::from_data(d, now).is_some(),
            "energy" => d.energy(now).is_some(),
            "digest" => DigestView::from_data(d, now, wall.utc_s).is_some(),
            "nowplaying" => d.media(now).is_some_and(|(m, _)| m.playing()),
            "gallery" => GalleryView::from_data(d).is_some(),
            "printer" => PrinterView::from_data(d, now, false).is_some(),
            "vacuum" => VacuumView::from_data(d, now).is_some_and(|v| v.active()),
            _ => true,
        }
    }

    fn update_washer(&mut self, now: Instant, wall: &Wall, inp: &LwInputs) {
        let origin = *self.origin.get_or_insert(now);
        let w = inp.data.washer(now);
        let raw = WasherRaw {
            // A present block with a null program is "unknown" (keep last), not "off".
            program: match w {
                Some(w) => w.program.as_deref().unwrap_or("unknown"),
                None => "off",
            },
            state: w.and_then(|w| w.state.as_deref()).unwrap_or("off"),
            elapsed_s: w.and_then(|w| w.elapsed_s).unwrap_or(0.0),
            total_min: w.and_then(|w| w.total_min),
            remaining_min: w.and_then(|w| w.time_remaining_min),
        };
        let tod = i32::from(wall.local.hour) * 60 + i32::from(wall.local.minute);
        self.wview = self.washer.update(
            &raw,
            now.saturating_duration_since(origin).as_secs_f64(),
            self.t,
            tod,
            clock_cfg(&inp.settings.clock),
        );
        self.wstate = match &self.wview {
            None => WasherState::Idle,
            Some(v) if v.done => WasherState::Done,
            Some(v) if !v.known => WasherState::Detecting,
            Some(_) => WasherState::Running,
        };
    }

    fn update_hist(&mut self, now: Instant, wall: &Wall, inp: &LwInputs) {
        if self
            .hist_at
            .is_some_and(|a| now.saturating_duration_since(a) < Duration::from_secs(1))
        {
            return;
        }
        if let Some(e) = inp.data.energy(now) {
            self.hist_at = Some(now);
            self.hist.seed(&e.history_48);
            if let Some(w) = e.house_w {
                self.hist.push(wall.utc_s, w);
            }
        }
    }

    /// Alerts with first-seen stamps; drops P1 garage with an unknown `since` younger than 10 min.
    fn resolve(&mut self, now: Instant, wall: &Wall, inp: &LwInputs) -> Vec<Act> {
        let mut acts = Vec::new();
        let (mut nleak, mut keys) = (0usize, Vec::new());
        for a in alerts(&inp.data, now, wall, &self.wstate) {
            let (key, label, since) = match &a {
                Alert::P0 { kind, since } => {
                    let idx = if *kind == P0Kind::Leak {
                        nleak += 1;
                        nleak - 1
                    } else {
                        0
                    };
                    let label = p0_label(&inp.data, now, *kind, idx);
                    (format!("p0:{}:{label}", kind.name()), label, *since)
                }
                Alert::P1 { kind, label, since } => {
                    (format!("p1:{}:{label}", kind.name()), label.clone(), *since)
                }
            };
            let first = *self.seen.entry(key.clone()).or_insert(now);
            keys.push(key.clone());
            let garage_unknown = matches!(
                &a,
                Alert::P1 {
                    kind: P1Kind::Garage,
                    since: None,
                    ..
                }
            );
            if garage_unknown && now.saturating_duration_since(first).as_secs_f64() <= GARAGE_OPEN_S
            {
                continue;
            }
            acts.push(Act {
                alert: a,
                key,
                since: since.unwrap_or(first),
                label,
            });
        }
        self.seen.retain(|k, _| keys.contains(k));
        acts
    }

    fn slots(&self, kind: LoopKind, now: Instant, wall: &Wall, inp: &LwInputs) -> Vec<Slot> {
        let s = |id, secs, ord| Slot { id, secs, ord };
        match kind {
            LoopKind::Home => {
                // Now playing follows Weather and Energy while a player is playing.
                let np = self.available("nowplaying", now, wall, inp);
                let mut v = vec![s("weather", WEATHER_S, 0)];
                if np {
                    v.push(s("nowplaying", NOWPLAYING_S, 1));
                }
                if self.alm_ok {
                    v.push(s("almanac", ALMANAC_S, 2));
                }
                for (id, secs, ord) in [
                    ("calendar", CALENDAR_S, 3),
                    ("energy", ENERGY_S, 4),
                    ("gallery", GALLERY_S, 5),
                    ("nowplaying", NOWPLAYING_S, 6),
                    ("printer", PRINTER_S, 7),
                    ("vacuum", VACUUM_S, 8),
                    ("air", COND_S, 9),
                    ("digest", COND_S, 10),
                ] {
                    // The second now-playing slot exists only behind an Energy slot.
                    let ok = if id == "nowplaying" {
                        np && v.iter().any(|x| x.id == "energy")
                    } else {
                        self.available(id, now, wall, inp)
                    };
                    if ok {
                        v.push(s(id, secs, ord));
                    }
                }
                if v.len() == 1 {
                    // Weather alone loops every 30 s (the old Weather + Almanac cycle).
                    v[0].secs = WEATHER_S + ALMANAC_S;
                }
                v
            }
            LoopKind::Laundry => {
                let dryer = inp.data.dryer(now).is_some_and(|d| d.running == Some(true));
                let main = if dryer {
                    Some("dryer")
                } else if self.wview.is_some() {
                    Some("washer")
                } else {
                    None
                };
                let mut v = Vec::new();
                if let Some(m) = main {
                    v.push(s(m, LAUNDRY_S, 0));
                }
                v.push(s("weather", LAUNDRY_WEATHER_S, 1));
                v
            }
        }
    }

    /// The scene of the loop at `now`, advancing across expired slots. Returns `(id, loop_start)`.
    fn pick(&mut self, now: Instant, kind: LoopKind, slots: &[Slot]) -> (&'static str, bool) {
        let mut started = false;
        if self.kind != Some(kind) {
            self.kind = Some(kind);
            self.cur = None;
        }
        let first = &slots[0];
        let Some(mut cur) = self.cur.take() else {
            self.loop_n += 1;
            self.cur = Some(Cur {
                p3: false,
                id: first.id,
                ord: first.ord,
                start: now,
            });
            return (first.id, true);
        };
        let mut skip = std::mem::take(&mut self.skip) && slots.len() > 1;
        for _ in 0..64 {
            let dur = if cur.p3 {
                Some(P3_S)
            } else {
                slots.iter().find(|x| x.id == cur.id).map(|x| x.secs)
            };
            let expired =
                dur.is_none_or(|d| now.saturating_duration_since(cur.start).as_secs() >= d);
            if !expired && !skip {
                break;
            }
            let start = match (dur, skip) {
                (Some(d), false) => cur.start + Duration::from_secs(d),
                _ => now,
            };
            skip = false;
            let p3 = if kind == LoopKind::Home {
                self.p3.take()
            } else {
                None
            };
            // The regular next slot is that scene already: no double showing.
            let next_id = slots.iter().find(|x| x.ord > cur.ord).map(|x| x.id);
            let p3 = p3.filter(|id| Some(*id) != next_id);
            cur = match p3 {
                Some(id) => Cur {
                    p3: true,
                    id,
                    ord: cur.ord,
                    start,
                },
                None => match slots.iter().find(|x| x.ord > cur.ord) {
                    Some(x) => Cur {
                        p3: false,
                        id: x.id,
                        ord: x.ord,
                        start,
                    },
                    None => {
                        self.loop_n += 1;
                        started = true;
                        Cur {
                            p3: false,
                            id: first.id,
                            ord: first.ord,
                            start,
                        }
                    }
                },
            };
        }
        let id = cur.id;
        self.cur = Some(cur);
        (id, started)
    }

    /// One scheduling step. `mode` carries the pin (`LwMode::Playlist`) or a test card.
    pub fn tick(&mut self, now: Instant, wall: &Wall, inp: &LwInputs, mode: &LwMode) -> Plan {
        self.update_washer(now, wall, inp);
        self.update_hist(now, wall, inp);
        let music = self.available("nowplaying", now, wall, inp);
        if music && !self.music {
            self.insert_next("nowplaying");
        } else if !music && self.p3 == Some("nowplaying") {
            self.p3 = None;
        }
        self.music = music;
        let gal = GalleryView::from_data(&inp.data).and_then(|_| {
            inp.data
                .images
                .0
                .info(super::image::Slot::Gallery)
                .map(|i| i.rev)
        });
        if gal.is_some() && gal != self.gal_rev {
            self.insert_next("gallery");
        } else if gal.is_none() && self.p3 == Some("gallery") {
            self.p3 = None;
        }
        self.gal_rev = gal;
        let printing = inp
            .data
            .printer(now)
            .is_some_and(|p| p.state.as_deref() == Some("printing"));
        if printing && !self.printing {
            self.insert_next("printer");
        } else if !printing && self.p3 == Some("printer") {
            self.p3 = None;
        }
        self.printing = printing;
        let card = matches!(mode, LwMode::TestCard { until, .. } if now < *until);
        let pin = match mode {
            LwMode::Playlist(p) => *p,
            LwMode::TestCard { .. } => LwPlaylist::Auto,
        };
        let night_win = inp.data.night_force(now) || in_night_window(inp, wall);
        // P0 preempts test cards; P1 stays suppressed while a card shows.
        let secs = now
            .saturating_duration_since(self.origin.unwrap_or(now))
            .as_secs();
        let key = (inp.rev, secs, self.wstate);
        if self.acts_key != Some(key) {
            self.acts = self.resolve(now, wall, inp);
            self.acts_key = Some(key);
        }
        let acts = std::mem::take(&mut self.acts);
        self.p0 = acts
            .iter()
            .filter_map(|a| match &a.alert {
                Alert::P0 { kind, .. } => Some(kind.name()),
                _ => None,
            })
            .collect();
        self.p1 = acts
            .iter()
            .filter_map(|a| match &a.alert {
                Alert::P1 { kind, .. } => Some(kind.name()),
                _ => None,
            })
            .collect();

        // P2 playlist choice. Ride (`ride.active`) is a stub: never.
        let dryer_run = inp.data.dryer(now).is_some_and(|d| d.running == Some(true));
        let laundry_live = matches!(self.wstate, WasherState::Detecting | WasherState::Running)
            || dryer_run
            || (self.wstate == WasherState::Done && !night_win);
        enum P2 {
            Laundry,
            Night,
            Home,
        }
        let p2 = match pin {
            LwPlaylist::Auto if laundry_live => P2::Laundry,
            LwPlaylist::Auto if night_win => P2::Night,
            LwPlaylist::Auto | LwPlaylist::Home => P2::Home,
            LwPlaylist::Night => P2::Night,
            LwPlaylist::Laundry => P2::Laundry,
        };
        let mut loop_start = false;
        let scene = match p2 {
            P2::Night => {
                self.reset_loop();
                "night"
            }
            P2::Home | P2::Laundry if card => "weather",
            P2::Home | P2::Laundry => {
                let kind = if matches!(p2, P2::Home) {
                    LoopKind::Home
                } else {
                    LoopKind::Laundry
                };
                let sk = (
                    inp.rev,
                    secs,
                    matches!(kind, LoopKind::Home),
                    self.alm_ok,
                    self.wstate,
                    self.wview.is_some(),
                );
                if self.slots_cache.as_ref().is_none_or(|c| c.0 != sk) {
                    self.slots_cache = Some((sk, self.slots(kind, now, wall, inp)));
                }
                let slots = self.slots_cache.take().unwrap();
                let (id, st) = self.pick(now, kind, &slots.1);
                self.slots_cache = Some(slots);
                loop_start = st;
                id
            }
        };
        let night = scene == "night";

        // P0 takeover.
        let p0 = acts.iter().find(|a| matches!(a.alert, Alert::P0 { .. }));
        match p0 {
            Some(a) => {
                if let (Alert::P0 { kind, .. }, true) =
                    (&a.alert, self.tk.as_ref().is_none_or(|k| k.key != a.key))
                {
                    let since_s = now.saturating_duration_since(a.since).as_secs_f64();
                    self.takeover_gen += 1;
                    self.tk = Some(Takeover {
                        key: a.key.clone(),
                        view: p0_view(*kind, &a.label, since_s),
                    });
                }
            }
            None => self.tk = None,
        }

        // P1 banner: 8 s every 60 s; Night shows the corner icon instead.
        let p1: Vec<&Act> = acts
            .iter()
            .filter(|a| matches!(a.alert, Alert::P1 { .. }))
            .collect();
        let eligible = !p1.is_empty() && self.tk.is_none() && !night && !card;
        if let Some(b) = &self.banner {
            if !eligible || now.saturating_duration_since(b.start).as_secs_f64() >= SHOW_S {
                self.next_banner = Some(b.start + BANNER_PERIOD);
                self.banner = None;
            }
        }
        if p1.is_empty() {
            self.next_banner = None;
        } else if eligible && self.banner.is_none() && self.next_banner.is_none_or(|n| now >= n) {
            let a = p1[self.banner_n % p1.len()];
            self.banner_n += 1;
            if let Alert::P1 { kind, label, .. } = &a.alert {
                self.overlay_gen += 1;
                self.banner = Some(Banner {
                    start: now,
                    view: p1_view(*kind, label, &p1_detail(*kind, a.since, now)),
                });
            }
        }

        let overlay = self.banner.as_ref().map(|b| b.view.clone());
        let takeover = self.tk.as_ref().map(|k| k.view.clone());
        let corner = (night && takeover.is_none() && !card)
            .then(|| {
                p1.first().map(|a| match &a.alert {
                    Alert::P1 { kind, .. } => *kind,
                    Alert::P0 { .. } => P1Kind::Garage,
                })
            })
            .flatten();
        let strip = if takeover.is_some() {
            StripOverride::P0Pulse
        } else if corner.is_some() {
            StripOverride::NightLed
        } else if overlay.is_some() {
            StripOverride::P1Ends
        } else {
            StripOverride::None
        };
        self.acts = acts;
        Plan {
            pause_events: takeover.is_some() || overlay.is_some(),
            bright_k: if takeover.is_some() && night {
                NIGHT_P0_K
            } else {
                1.0
            },
            base: Sel {
                scene,
                world: None,
                t0: self.t,
            },
            overlay,
            overlay_gen: self.overlay_gen,
            takeover,
            takeover_gen: self.takeover_gen,
            strip,
            corner,
            loop_start,
        }
    }
}

fn p1_detail(kind: P1Kind, since: Instant, now: Instant) -> String {
    match kind {
        P1Kind::Garage => {
            let m = now.saturating_duration_since(since).as_secs() / 60;
            format!("open {m}m")
        }
        P1Kind::Window => "HVAC on".into(),
        P1Kind::Event => {
            let s = since.saturating_duration_since(now).as_secs_f64();
            format!("in {}m", (s / 60.0).ceil().max(1.0) as u64)
        }
        P1Kind::LaundryDone => "done".into(),
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::lw::data::{
        LwCalEvent, LwCalendar, LwEnergy, LwGarage, LwHouse, LwLeak, LwSnapshot, LwUps, LwWasher,
        LwWindow,
    };
    use crate::lw::TimeStatus;
    use crate::models::LwSettings;
    use crate::pages::LocalTime;
    use std::sync::Arc;

    /// 2026-01-01T12:00:00Z.
    const UTC: f64 = 1_767_268_800.0;

    fn wall(h: u8) -> Wall {
        Wall {
            utc_s: UTC,
            local: LocalTime {
                year: 2026,
                month: 1,
                day: 1,
                weekday: 4,
                hour: h,
                minute: 0,
                second: 0,
            },
        }
    }

    fn inp(snap: &LwSnapshot, at: Instant) -> LwInputs {
        let mut d = LwData::default();
        d.apply(snap, at, true);
        LwInputs {
            settings: LwSettings::default(),
            data: Arc::new(d),
            rev: 1,
            time: TimeStatus::default(),
            control: None,
        }
    }

    fn washer(state: &str) -> LwSnapshot {
        LwSnapshot {
            washer: Some(Some(LwWasher {
                state: Some(state.into()),
                program: Some("Cottons Medium".into()),
                elapsed_s: Some(600.0),
                total_min: Some(35.0),
                time_remaining_min: Some(25.0),
            })),
            ..LwSnapshot::default()
        }
    }

    fn house(h: LwHouse) -> LwSnapshot {
        LwSnapshot {
            house: Some(Some(h)),
            ..LwSnapshot::default()
        }
    }

    fn garage(since: Option<&str>) -> LwHouse {
        LwHouse {
            garage: vec![LwGarage {
                label: "Garage".into(),
                open: Some(true),
                since: since.map(String::from),
            }],
            ..LwHouse::default()
        }
    }

    const AUTO: LwMode = LwMode::Playlist(LwPlaylist::Auto);
    const NIGHT: LwMode = LwMode::Playlist(LwPlaylist::Night);

    fn at(t0: Instant, s: f64) -> Instant {
        t0 + Duration::from_secs_f64(s)
    }

    #[test]
    fn arbitration_table() {
        let t0 = Instant::now();
        let none = LwSnapshot::default();
        let dryer = LwSnapshot {
            dryer: Some(Some(crate::lw::data::LwDryer {
                running: Some(true),
                since: None,
            })),
            ..LwSnapshot::default()
        };
        // (snapshot, local hour, expected scene)
        let rows: [(&LwSnapshot, u8, &str); 8] = [
            (&none, 12, "weather"),
            (&none, 23, "night"),
            (&washer("running"), 12, "washer"),
            (&washer("running"), 23, "washer"),
            (&washer("detecting"), 12, "washer"),
            (&dryer, 12, "dryer"),
            (&washer("finished"), 12, "washer"),
            (&washer("finished"), 23, "night"),
        ];
        for (n, (snap, h, want)) in rows.iter().enumerate() {
            let mut s = Sched::new();
            let i = inp(snap, t0);
            let p = s.tick(t0, &wall(*h), &i, &AUTO);
            assert_eq!(p.base.scene, *want, "row {n}");
        }
        // Dryer and washer running together: the dryer scene shows the split.
        let mut both = washer("running");
        both.dryer = dryer.dryer.clone();
        let mut s = Sched::new();
        assert_eq!(
            s.tick(t0, &wall(12), &inp(&both, t0), &AUTO).base.scene,
            "dryer"
        );
    }

    #[test]
    fn pin_disables_p2_and_p0_still_preempts() {
        let t0 = Instant::now();
        let i = inp(&washer("running"), t0);
        let mut s = Sched::new();
        let home = LwMode::Playlist(LwPlaylist::Home);
        assert_eq!(s.tick(t0, &wall(12), &i, &home).base.scene, "weather");
        let mut s = Sched::new();
        assert_eq!(s.tick(t0, &wall(12), &i, &NIGHT).base.scene, "night");
        // Pinned Laundry with nothing running: Weather only.
        let mut s = Sched::new();
        let l = LwMode::Playlist(LwPlaylist::Laundry);
        let idle = inp(&LwSnapshot::default(), t0);
        assert_eq!(s.tick(t0, &wall(12), &idle, &l).base.scene, "weather");
        // P0 under a pin.
        let mut snap = washer("running");
        snap.house = house(LwHouse {
            alarm: Some("triggered".into()),
            ..LwHouse::default()
        })
        .house;
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(12), &i, &home);
        assert!(p.takeover.is_some());
        assert_eq!(p.strip, StripOverride::P0Pulse);
        assert!(p.pause_events);
    }

    #[test]
    fn p0_takeover_is_40_percent_under_night() {
        let t0 = Instant::now();
        let snap = house(LwHouse {
            leaks: vec![LwLeak {
                label: "Basement".into(),
                wet: Some(true),
            }],
            ..LwHouse::default()
        });
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(23), &i, &AUTO);
        assert_eq!(p.base.scene, "night");
        assert_eq!(p.bright_k, NIGHT_P0_K);
        let v = p.takeover.unwrap();
        assert_eq!(v.kind, AlertKind::Leak);
        assert_eq!(v.line_b, "Basement");
        assert_eq!(p.corner, None);
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(12), &i, &AUTO);
        assert_eq!(p.bright_k, 1.0);
        // Cleared when the leak dries.
        let dry = inp(&LwSnapshot::default(), at(t0, 5.0));
        assert!(s
            .tick(at(t0, 5.0), &wall(12), &dry, &AUTO)
            .takeover
            .is_none());
    }

    #[test]
    fn battery_and_alarm_are_p0() {
        let t0 = Instant::now();
        let snap = LwSnapshot {
            energy: Some(Some(LwEnergy {
                ups: vec![LwUps {
                    name: "SRV".into(),
                    on_battery: Some(true),
                    ..LwUps::default()
                }],
                ..LwEnergy::default()
            })),
            ..LwSnapshot::default()
        };
        let i = inp(&snap, t0);
        let a = alerts(&i.data, t0, &wall(12), &WasherState::Idle);
        assert_eq!(
            a,
            vec![Alert::P0 {
                kind: P0Kind::Battery,
                since: None
            }]
        );
    }

    #[test]
    fn p1_banner_is_8s_every_60s() {
        let t0 = Instant::now();
        let snap = house(garage(Some("2026-01-01T11:40:00Z")));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        let w = wall(12);
        let p = s.tick(t0, &w, &i, &AUTO);
        let b = p.overlay.expect("banner at once");
        assert_eq!(b.label, "Garage");
        assert_eq!(b.detail, "open 20m");
        assert_eq!(p.strip, StripOverride::P1Ends);
        assert!(p.pause_events);
        let g1 = p.overlay_gen;
        assert!(s.tick(at(t0, 7.5), &w, &i, &AUTO).overlay.is_some());
        for t in [8.0, 8.1, 30.0, 59.9] {
            let p = s.tick(at(t0, t), &w, &i, &AUTO);
            assert!(p.overlay.is_none(), "t={t}");
            assert_eq!(p.strip, StripOverride::None);
            assert!(!p.pause_events);
        }
        let p = s.tick(at(t0, 60.0), &w, &i, &AUTO);
        assert!(p.overlay.is_some());
        assert_eq!(p.overlay_gen, g1 + 1);
        assert!(s.tick(at(t0, 68.5), &w, &i, &AUTO).overlay.is_none());
        // Condition gone: no banner.
        let none = inp(&LwSnapshot::default(), at(t0, 100.0));
        assert!(s.tick(at(t0, 120.0), &w, &none, &AUTO).overlay.is_none());
    }

    #[test]
    fn garage_open_under_10_min_is_quiet_and_unknown_since_ages_from_first_seen() {
        let t0 = Instant::now();
        let w = wall(12);
        let recent = inp(&house(garage(Some("2026-01-01T11:55:00Z"))), t0);
        assert!(alerts(&recent.data, t0, &w, &WasherState::Idle).is_empty());
        let unknown = inp(&house(garage(None)), t0);
        let mut s = Sched::new();
        assert!(s.tick(t0, &w, &unknown, &AUTO).overlay.is_none());
        assert!(s.tick(at(t0, 599.0), &w, &unknown, &AUTO).overlay.is_none());
        let p = s.tick(at(t0, 601.0), &w, &unknown, &AUTO);
        assert_eq!(p.overlay.unwrap().detail, "open 10m");
    }

    #[test]
    fn window_event_and_laundry_done_are_p1() {
        let t0 = Instant::now();
        let w = wall(12);
        let mut snap = house(LwHouse {
            hvac_running: Some(true),
            windows: vec![LwWindow {
                label: "Kitchen".into(),
                initial: "KT".into(),
                open: Some(true),
            }],
            ..LwHouse::default()
        });
        snap.calendar = Some(Some(LwCalendar {
            events: vec![
                LwCalEvent {
                    title: "Standup".into(),
                    start: "2026-01-01T12:07:00Z".into(),
                    end: "2026-01-01T12:30:00Z".into(),
                    all_day: false,
                },
                LwCalEvent {
                    title: "Later".into(),
                    start: "2026-01-01T15:00:00Z".into(),
                    end: "2026-01-01T16:00:00Z".into(),
                    all_day: false,
                },
            ],
        }));
        let i = inp(&snap, t0);
        let a = alerts(&i.data, t0, &w, &WasherState::Done);
        let kinds: Vec<_> = a
            .iter()
            .map(|a| match a {
                Alert::P1 { kind, .. } => *kind,
                Alert::P0 { .. } => panic!("p0"),
            })
            .collect();
        assert_eq!(kinds, [P1Kind::Window, P1Kind::Event, P1Kind::LaundryDone]);
        // No HVAC: the window is quiet. Event further than 10 min: quiet.
        snap.house = house(LwHouse {
            windows: vec![LwWindow {
                open: Some(true),
                ..LwWindow::default()
            }],
            ..LwHouse::default()
        })
        .house;
        let i = inp(&snap, t0);
        let a = alerts(&i.data, at(t0, 0.0), &wall(12), &WasherState::Idle);
        assert_eq!(a.len(), 1);
        let d = p1_detail(P1Kind::Event, at(t0, 420.0), t0);
        assert_eq!(d, "in 7m");
    }

    #[test]
    fn night_shows_corner_icon_and_one_amber_led_not_a_banner() {
        let t0 = Instant::now();
        let i = inp(&house(garage(Some("2026-01-01T11:00:00Z"))), t0);
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(23), &i, &AUTO);
        assert_eq!(p.base.scene, "night");
        assert!(p.overlay.is_none());
        assert_eq!(p.corner, Some(P1Kind::Garage));
        assert_eq!(p.strip, StripOverride::NightLed);
        assert_eq!(p.bright_k, 1.0);
        let mut strip = vec![[0u8; 3]; STRIPN];
        apply_strip(p.strip, &mut strip, 0.0);
        assert_eq!(strip[0], scl(p::WARN, 0.05));
        assert!(strip[1..].iter().all(|c| *c == [0; 3]));
        // Day: no corner.
        let mut s = Sched::new();
        assert_eq!(s.tick(t0, &wall(12), &i, &AUTO).corner, None);
    }

    #[test]
    fn laundry_done_holds_30_min_and_resets_on_a_new_cycle() {
        let t0 = Instant::now();
        let w = wall(12);
        let mut s = Sched::new();
        let run = inp(&washer("running"), t0);
        assert_eq!(s.tick(t0, &w, &run, &AUTO).base.scene, "washer");
        assert_eq!(s.washer_state(), WasherState::Running);
        let done = |at_s: f64| inp(&washer("finished"), at(t0, at_s));
        s.tick(at(t0, 100.0), &w, &done(100.0), &AUTO);
        assert_eq!(s.washer_state(), WasherState::Done);
        // The HA state may go off while the hold runs.
        let off = inp(&LwSnapshot::default(), at(t0, 200.0));
        let p = s.tick(at(t0, 29.0 * 60.0), &w, &off, &AUTO);
        assert_eq!(s.washer_state(), WasherState::Done);
        assert_eq!(p.base.scene, "washer");
        let p = s.tick(at(t0, 100.0 + 31.0 * 60.0), &w, &off, &AUTO);
        assert_eq!(s.washer_state(), WasherState::Idle);
        assert_eq!(p.base.scene, "weather");
        // A new cycle starting inside the hold replaces it.
        let mut s = Sched::new();
        s.tick(t0, &w, &done(0.0), &AUTO);
        assert_eq!(s.washer_state(), WasherState::Done);
        let again = inp(&washer("running"), at(t0, 600.0));
        s.tick(at(t0, 600.0), &w, &again, &AUTO);
        assert_eq!(s.washer_state(), WasherState::Running);
    }

    #[test]
    fn laundry_loop_is_30s_washer_then_10s_weather() {
        let t0 = Instant::now();
        let w = wall(12);
        let i = inp(&washer("running"), t0);
        let mut s = Sched::new();
        let scene = |s: &mut Sched, t: f64| s.tick(at(t0, t), &w, &i, &AUTO).base.scene;
        assert_eq!(scene(&mut s, 0.0), "washer");
        assert_eq!(scene(&mut s, 29.0), "washer");
        assert_eq!(scene(&mut s, 31.0), "weather");
        assert_eq!(scene(&mut s, 39.0), "weather");
        assert_eq!(scene(&mut s, 41.0), "washer");
    }

    #[test]
    fn home_loop_adds_data_cards_and_skips_missing_or_stale() {
        let t0 = Instant::now();
        let w = wall(12);
        let mut snap = LwSnapshot::default();
        snap.energy = Some(Some(LwEnergy {
            house_w: Some(900.0),
            ..LwEnergy::default()
        }));
        snap.calendar = Some(Some(LwCalendar {
            events: vec![LwCalEvent {
                title: "Later".into(),
                start: "2026-01-01T15:00:00Z".into(),
                end: "2026-01-01T16:00:00Z".into(),
                all_day: false,
            }],
        }));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        s.alm_ok = true;
        let mut seen = Vec::new();
        for k in 0..70 {
            let id = s.tick(at(t0, f64::from(k)), &w, &i, &AUTO).base.scene;
            if seen.last() != Some(&id) {
                seen.push(id);
            }
        }
        // 20 + 10 + 12 + 12 = 54 s, then it wraps.
        assert_eq!(
            seen,
            ["weather", "almanac", "calendar", "energy", "weather"]
        );
        // Energy goes stale after 5 minutes: it is skipped.
        let late = at(t0, 400.0);
        let mut s = Sched::new();
        s.alm_ok = true;
        let mut seen = Vec::new();
        for k in 0..60 {
            let id = s.tick(at(late, f64::from(k)), &w, &i, &AUTO).base.scene;
            if seen.last() != Some(&id) {
                seen.push(id);
            }
        }
        assert!(!seen.contains(&"energy"));
        assert!(seen.contains(&"calendar"));
    }

    #[test]
    fn stale_blocks_clear_alerts() {
        let t0 = Instant::now();
        let w = wall(12);
        let mut snap = house(LwHouse {
            alarm: Some("triggered".into()),
            ..LwHouse::default()
        });
        snap.energy = Some(Some(LwEnergy {
            on_battery_any: Some(true),
            ..LwEnergy::default()
        }));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        assert!(s.tick(t0, &w, &i, &AUTO).takeover.is_some());
        let n = alerts(&i.data, at(t0, 4.0 * 60.0), &w, &WasherState::Idle);
        assert_eq!(n.len(), 2);
        // Energy (5 min) expires first; the alarm stays until the house block (24 h) does.
        let n = alerts(&i.data, at(t0, 6.0 * 60.0), &w, &WasherState::Idle);
        assert_eq!(n.len(), 1);
        let p = s.tick(at(t0, 6.0 * 60.0), &w, &i, &AUTO);
        assert!(p.takeover.is_some());
        let day = at(t0, 25.0 * 3600.0);
        assert!(alerts(&i.data, day, &w, &WasherState::Idle).is_empty());
        let p = s.tick(day, &w, &i, &AUTO);
        assert!(p.takeover.is_none());
        assert_eq!(p.strip, StripOverride::None);
    }

    #[test]
    fn strip_never_flashes_faster_than_3_hz() {
        // P0 pulse: count direction changes of the level over 10 s sampled at 1 kHz.
        let (mut last, mut dir, mut turns) = (pulse_k(0.0), 0i8, 0u32);
        for n in 1..10_000 {
            let k = pulse_k(f64::from(n) / 1000.0);
            let d = if k > last {
                1
            } else if k < last {
                -1
            } else {
                0
            };
            if d != 0 && dir != 0 && d != dir {
                turns += 1;
            }
            if d != 0 {
                dir = d;
            }
            last = k;
        }
        // Each cycle has one peak and one trough: turns / 2 / 10 s <= 3 Hz.
        assert!(turns / 2 <= 3 * 10, "{turns}");
        assert!((pulse_k(0.0) - 0.3).abs() < 1e-9);
        // P1 ends are static: same colours at any time.
        let (mut a, mut b) = (vec![[0u8; 3]; STRIPN], vec![[0u8; 3]; STRIPN]);
        apply_strip(StripOverride::P1Ends, &mut a, 0.0);
        apply_strip(StripOverride::P1Ends, &mut b, 0.37);
        assert_eq!(a, b);
        assert_eq!(a.iter().filter(|c| **c != [0; 3]).count(), 12);
    }

    #[test]
    fn test_card_suppresses_interrupts() {
        let t0 = Instant::now();
        let i = inp(
            &house(LwHouse {
                alarm: Some("triggered".into()),
                ..LwHouse::default()
            }),
            t0,
        );
        let m = LwMode::TestCard {
            id: "seam".into(),
            until: at(t0, 10.0),
        };
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(12), &i, &m);
        assert!(p.takeover.is_some(), "P0 preempts a card");
        let i1 = inp(
            &house(LwHouse {
                hvac_running: Some(true),
                windows: vec![LwWindow {
                    open: Some(true),
                    ..LwWindow::default()
                }],
                ..LwHouse::default()
            }),
            t0,
        );
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(12), &i1, &m);
        assert!(p.takeover.is_none() && p.overlay.is_none(), "P1 suppressed");
        let m2 = LwMode::Playlist(LwPlaylist::Auto);
        assert!(s.tick(at(t0, 11.0), &wall(12), &i1, &m2).overlay.is_some());
    }

    #[test]
    fn next_skips_a_slot_and_p3_inserts_one() {
        let t0 = Instant::now();
        let w = wall(12);
        let i = inp(&LwSnapshot::default(), t0);
        let mut s = Sched::new();
        s.alm_ok = true;
        assert_eq!(s.tick(t0, &w, &i, &AUTO).base.scene, "weather");
        s.next();
        assert_eq!(s.tick(at(t0, 1.0), &w, &i, &AUTO).base.scene, "almanac");
        s.insert_next("calendar");
        s.next();
        assert_eq!(s.tick(at(t0, 2.0), &w, &i, &AUTO).base.scene, "calendar");
    }

    fn media(state: &str) -> LwSnapshot {
        LwSnapshot {
            media: Some(Some(crate::lw::data::LwMedia {
                state: Some(state.into()),
                title: "T".into(),
                ..Default::default()
            })),
            ..LwSnapshot::default()
        }
    }

    fn scene_at(s: &mut Sched, t0: Instant, i: &LwInputs, secs: f64) -> &'static str {
        s.tick(at(t0, secs), &wall(12), i, &AUTO).base.scene
    }

    #[test]
    fn now_playing_follows_weather_and_energy_while_playing() {
        let t0 = Instant::now();
        let mut snap = media("playing");
        snap.energy = Some(Some(LwEnergy {
            house_w: Some(500.0),
            ..LwEnergy::default()
        }));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        // Weather 20, now playing 15, energy 12, now playing 15, then the loop restarts.
        let got: Vec<_> = [0.0, 19.0, 21.0, 34.0, 36.0, 46.0, 48.0, 61.0, 63.0]
            .iter()
            .map(|t| scene_at(&mut s, t0, &i, *t))
            .collect();
        assert_eq!(
            got,
            [
                "weather",
                "weather",
                "nowplaying",
                "nowplaying",
                "energy",
                "energy",
                "nowplaying",
                "nowplaying",
                "weather"
            ]
        );
        // Paused: no now playing.
        let mut snap = media("paused");
        snap.energy = Some(Some(LwEnergy::default()));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        let seen: Vec<_> = (0..90)
            .map(|t| scene_at(&mut s, t0, &i, f64::from(t)))
            .collect();
        assert!(!seen.contains(&"nowplaying"));
    }

    fn photo() -> crate::lw::image::Photo {
        use crate::lw::image::{quant_gallery, GAL_H, GAL_W};
        let f = vec![120f32; GAL_W * GAL_H * 3];
        (
            std::sync::Arc::new(quant_gallery(&f, Default::default())),
            std::sync::Arc::new(crate::lw::image::GalSrc {
                f,
                orig: std::sync::Arc::new(crate::lw::image::Rgb8 {
                    w: 1,
                    h: 1,
                    px: vec![0; 3],
                }),
            }),
        )
    }

    #[test]
    fn gallery_follows_energy_for_20_s_and_a_new_photo_raises_p3() {
        let t0 = Instant::now();
        let mut snap = LwSnapshot::default();
        snap.energy = Some(Some(LwEnergy {
            house_w: Some(500.0),
            ..LwEnergy::default()
        }));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        // No photo: weather 20, energy 12 (no almanac in this fixture), then back to weather.
        let seen: Vec<_> = (0..70)
            .map(|t| scene_at(&mut s, t0, &i, f64::from(t)))
            .collect();
        assert!(!seen.contains(&"gallery"));
        // A photo exists from the start: the regular slot follows energy and lasts 20 s.
        let i = inp(&snap, t0);
        i.data.images.0.install_gallery(photo());
        let mut s = Sched::new();
        s.gal_rev = i
            .data
            .images
            .0
            .info(super::super::image::Slot::Gallery)
            .map(|x| x.rev);
        let got: Vec<_> = (0..90)
            .map(|t| scene_at(&mut s, t0, &i, f64::from(t)))
            .collect();
        let first = got.iter().position(|x| *x == "gallery").unwrap();
        let n = got[first..].iter().take_while(|x| **x == "gallery").count();
        assert_eq!(got[first - 1], "energy");
        assert!((19..=21).contains(&n), "{n}");
        // A new photo while the loop is elsewhere shows next, once, for 10 s.
        let mut s = Sched::new();
        assert_eq!(scene_at(&mut s, t0, &i, 0.0), "weather");
        i.data.images.0.install_gallery(photo());
        let at5: Vec<_> = (5..40)
            .map(|t| scene_at(&mut s, t0, &i, f64::from(t)))
            .collect();
        assert_eq!(at5[0], "weather");
        assert!(at5.contains(&"gallery"));
    }

    #[test]
    fn music_start_raises_p3_once() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        s.alm_ok = true;
        let idle = inp(&LwSnapshot::default(), t0);
        assert_eq!(scene_at(&mut s, t0, &idle, 0.0), "weather");
        // Music starts mid-weather: it follows at once (the regular slot is next anyway).
        let play = inp(&media("playing"), at(t0, 5.0));
        assert_eq!(scene_at(&mut s, t0, &play, 5.0), "weather");
        assert_eq!(scene_at(&mut s, t0, &play, 21.0), "nowplaying");
        assert_eq!(scene_at(&mut s, t0, &play, 40.0), "almanac");
        // Music stops: a pending insert is dropped.
        s.insert_next("nowplaying");
        let stop = inp(&media("idle"), at(t0, 41.0));
        scene_at(&mut s, t0, &stop, 41.0);
        assert_eq!(s.p3, None);
    }

    fn printer(state: &str) -> LwSnapshot {
        LwSnapshot {
            printer: Some(Some(crate::lw::data::LwPrinter {
                state: Some(state.into()),
                progress_pct: Some(40.0),
                ..Default::default()
            })),
            ..LwSnapshot::default()
        }
    }

    fn vacuum(state: &str, activity: Option<&str>) -> LwSnapshot {
        LwSnapshot {
            vacuum: Some(Some(crate::lw::data::LwVacuum {
                state: Some(state.into()),
                activity: activity.map(String::from),
                ..Default::default()
            })),
            ..LwSnapshot::default()
        }
    }

    fn cal() -> LwCalendar {
        LwCalendar {
            events: vec![LwCalEvent {
                title: "Later".into(),
                start: "2026-01-01T15:00:00Z".into(),
                end: "2026-01-01T16:00:00Z".into(),
                all_day: false,
            }],
        }
    }

    #[test]
    fn printer_card_lives_while_the_block_does() {
        let t0 = Instant::now();
        let w = wall(12);
        let s = Sched::new();
        let avail = |snap: &LwSnapshot| {
            let i = inp(snap, t0);
            s.available("printer", t0, &w, &i)
        };
        // Every job state shows; finish and failed keep their DONE / FAILED card.
        for st in ["prepare", "printing", "paused", "finish", "failed"] {
            assert!(avail(&printer(st)), "{st}");
        }
        // No job (or an unknown state) shows nothing.
        for st in ["idle", "unknown", "slicing", ""] {
            assert!(!avail(&printer(st)), "{st}");
        }
        // finish, then HA sends null: the slot is gone.
        let mut d = LwData::default();
        d.apply(&printer("finish"), t0, true);
        assert!(d.printer(t0).is_some());
        let clear = LwSnapshot {
            printer: Some(None),
            ..LwSnapshot::default()
        };
        d.apply(&clear, t0, false);
        assert!(d.printer(t0).is_none());
        // Stale after 24 h.
        let mut d = LwData::default();
        d.apply(&printer("printing"), t0, true);
        assert!(d.printer(at(t0, 86_399.0)).is_some());
        assert!(d.printer(at(t0, 86_401.0)).is_none());
    }

    #[test]
    fn vacuum_card_needs_work_to_show() {
        let t0 = Instant::now();
        let w = wall(12);
        let s = Sched::new();
        let avail = |st: &str, act: Option<&str>| {
            let i = inp(&vacuum(st, act), t0);
            s.available("vacuum", t0, &w, &i)
        };
        for (st, act, want) in [
            ("cleaning", Some("segment"), true),
            ("cleaning", None, true),
            ("returning", None, true),
            ("paused", None, true),
            ("error", None, true),
            ("docked", Some("charging"), false),
            ("docked", None, false),
            ("idle", None, false),
            ("docked", Some("emptying"), true),
            ("docked", Some("washing_mop"), true),
            ("docked", Some("going_wash"), true),
            ("unknown", None, false),
        ] {
            assert_eq!(avail(st, act), want, "{st} {act:?}");
        }
        // Gone with a null block.
        let mut d = LwData::default();
        d.apply(&vacuum("cleaning", None), t0, true);
        d.apply(
            &LwSnapshot {
                vacuum: Some(None),
                ..LwSnapshot::default()
            },
            t0,
            false,
        );
        assert!(d.vacuum(t0).is_none());
    }

    #[test]
    fn printer_and_vacuum_sit_after_gallery_before_air_for_12_s() {
        let t0 = Instant::now();
        let mut snap = printer("printing");
        snap.vacuum = vacuum("cleaning", None).vacuum;
        snap.air = Some(Some(crate::lw::data::LwAir {
            indoor_pm25: Some(20.0),
            ..Default::default()
        }));
        let i = inp(&snap, t0);
        let mut s = Sched::new();
        // The print is already running at the first tick: its regular slot is the next one anyway.
        let mut seen: Vec<(&str, u32)> = Vec::new();
        for k in 0..80 {
            let id = scene_at(&mut s, t0, &i, f64::from(k));
            match seen.last_mut() {
                Some((x, n)) if *x == id => *n += 1,
                _ => seen.push((id, 1)),
            }
        }
        assert_eq!(
            seen,
            [
                ("weather", 20),
                ("printer", 12),
                ("vacuum", 12),
                ("air", 10),
                ("weather", 20),
                ("printer", 6)
            ]
        );
    }

    #[test]
    fn a_print_start_raises_p3_once() {
        let t0 = Instant::now();
        let mut snap = LwSnapshot::default();
        snap.calendar = Some(Some(cal()));
        let idle = inp(&snap, t0);
        let mut s = Sched::new();
        assert_eq!(scene_at(&mut s, t0, &idle, 0.0), "weather");
        // The print starts mid-weather: it follows the weather, ahead of the calendar, for 10 s.
        let mut run = snap.clone();
        run.printer = printer("printing").printer;
        let on = inp(&run, at(t0, 5.0));
        assert_eq!(scene_at(&mut s, t0, &on, 5.0), "weather");
        assert_eq!(scene_at(&mut s, t0, &on, 21.0), "printer");
        assert_eq!(scene_at(&mut s, t0, &on, 32.0), "calendar");
        // Paused and printing again: another start, another insert.
        let mut hold = snap.clone();
        hold.printer = printer("paused").printer;
        let off = inp(&hold, at(t0, 33.0));
        scene_at(&mut s, t0, &off, 33.0);
        let again = inp(&run, at(t0, 34.0));
        scene_at(&mut s, t0, &again, 34.0);
        assert_eq!(s.p3, Some("printer"));
        // The print ends before it is shown: the insert is dropped.
        let end = inp(&snap, at(t0, 35.0));
        scene_at(&mut s, t0, &end, 35.0);
        assert_eq!(s.p3, None);
    }

    #[test]
    fn null_washer_program_is_unknown_not_off() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        let w = wall(12);
        s.tick(t0, &w, &inp(&washer("running"), t0), &AUTO);
        assert_eq!(s.washer_state(), WasherState::Running);
        // Program null (unknown/unavailable) while the state still says running: keep going.
        let mut snap = washer("running");
        snap.washer.as_mut().unwrap().as_mut().unwrap().program = None;
        let t1 = at(t0, 5.0);
        s.tick(t1, &w, &inp(&snap, t1), &AUTO);
        assert_eq!(s.washer_state(), WasherState::Running);
        // An explicit "off" ends the run.
        let mut off = washer("off");
        off.washer.as_mut().unwrap().as_mut().unwrap().program = Some("off".into());
        let t2 = at(t0, 10.0);
        s.tick(t2, &w, &inp(&off, t2), &AUTO);
        assert_eq!(s.washer_state(), WasherState::Idle);
    }
}
