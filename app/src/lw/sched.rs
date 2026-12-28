//! Scheduler (design §9): P2 playlist choice, P0/P1 interrupts, loops, strip override.
//! Pure: time is injected; no I/O. Owned by the Director (one `Sched` per Director).
//!  - P2 playlist: Ride (`ride.active` and fresh, or the summary showing) > Laundry (washer not Idle, dryer running, or done-hold 30 min;
//!    the done-hold alone does not leave Night, it shows as the P1 corner icon) > Night (window or
//!    `night_force`) > Home. A pinned `lw-<name>` disables P2 switching.
//!  - Home loop: Weather 20, Almanac 10, Calendar 12, Energy 12, Gallery 20, then conditional
//!    Printer 12 (any job state, DONE and FAILED cards included), Vacuum 12 (out cleaning, or the dock
//!    emptying or washing; docked and charging alone do not count), Air / digest 10 s each; missing/stale blocks are skipped. Now playing (15 s) follows Weather and Energy
//!    while a player is playing. Laundry loop: washer/dryer/split 30 s, Weather 10 s.
//!  - P0 takeover preempts everything (Night: `bright_k` 0.4). P1 banner 8 s every 60 s; Night:
//!    corner icon + one amber strip LED at 5%; Ride: none (nor on the summary). P3: `insert_next` hook (music start).
//!  - Events pause during takeover and banner (`Plan::pause_events`).

use super::data::{parse_rfc3339, LwData, LwRide};
use super::director::{clock_cfg, in_night_window};
use super::energy_hist::EnergyHist;
use super::gfx::canvas::{strip_color, STRIPN};
use super::gfx::color::{p, scl, Rgb};
use super::gfx::font::FontId;
use super::gfx::text::clean;
use super::image::{GalRow, ImageStore, Slot as ImgSlot};
use super::scenes::air::AirView;
use super::scenes::alert::{AlertKind, AlertView};
use super::scenes::banner::{fit, BannerKind, BannerView, SHOW_S};
use super::scenes::calendar::CalendarView;
use super::scenes::digest::DigestView;
use super::scenes::dryer::DryerView;
use super::scenes::gallery::{GalleryView, FRESH as GALLERY_FRESH};
use super::scenes::printer::PrinterView;
use super::scenes::ride::{zone_of, RideSumView, RideView};
use super::scenes::vacuum::VacuumView;
use super::scenes::washer::{WasherRaw, WasherSm, WasherView};
use super::{LwInputs, LwMode, LwPlaylist, Wall};
use crate::models::LwGalleryRow;
use crate::models::LwRotationMode;
use std::collections::{HashMap, VecDeque};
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
const COND_S: u64 = 10;
const LAUNDRY_S: u64 = 30;
const LAUNDRY_WEATHER_S: u64 = 10;
const P3_S: u64 = 10;
/// The summary card after a ride.
const RIDE_SUM_S: u64 = 20;
/// Power history drawn by the HUD, seconds.
const RIDE_HIST: usize = 64;
/// FTP estimate window, seconds, and its factor.
const FTP_WIN: usize = 1200;
const FTP_FACTOR: f64 = 0.95;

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
    /// The Weather turn moved on to its next world (`worlds_in_a_row`).
    pub world_next: bool,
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
    /// Reached by stepping back past the first slot: its end is not a loop boundary.
    wrapped: bool,
    id: &'static str,
    ord: u8,
    start: Instant,
    /// Worlds the Weather turn has finished.
    rep: u8,
}

struct Banner {
    start: Instant,
    view: BannerView,
}

/// Ride accumulator: samples once a second while a ride is active (RAM only; reset on the rising edge).
#[derive(Default)]
struct RideAcc {
    active: bool,
    /// Device time of the rising edge (elapsed fallback when `started` is missing).
    rise: Option<Instant>,
    /// `started` of the block (UTC seconds), when it parses.
    started: Option<i64>,
    /// Wall clock (UTC seconds) of the rising edge.
    rise_utc: f64,
    next: Option<Instant>,
    sum: f64,
    n: u32,
    max: f64,
    zones: [u32; 5],
    hist: VecDeque<f64>,
    win: VecDeque<f64>,
    win_sum: f64,
    /// Best average of any 20 minute window.
    best: Option<f64>,
    /// The last block seen while active (its distance and kcal fill the summary).
    live: Option<LwRide>,
    /// Elapsed seconds at the last active tick.
    elapsed: f64,
}

impl RideAcc {
    fn sample(&mut self, w: f64, ftp: f64) {
        self.sum += w;
        self.n += 1;
        self.max = self.max.max(w);
        self.zones[zone_of(w, ftp) - 1] += 1;
        if self.hist.len() == RIDE_HIST {
            self.hist.pop_front();
        }
        self.hist.push_back(w);
        self.win.push_back(w);
        self.win_sum += w;
        if self.win.len() > FTP_WIN {
            self.win_sum -= self.win.pop_front().unwrap_or(0.0);
        }
        if self.win.len() == FTP_WIN {
            let avg = self.win_sum / FTP_WIN as f64;
            self.best = Some(self.best.map_or(avg, |b| b.max(avg)));
        }
    }

    /// Best 20 minute average times 0.95; `None` until the ride has lasted 20 minutes.
    fn est_ftp(&self) -> Option<u32> {
        self.best.map(|b| (b * FTP_FACTOR).round() as u32)
    }
}

/// The finished ride, kept until the next one ends (a pinned Ride shows it again).
#[derive(Clone, Debug, PartialEq)]
struct RideSummary {
    elapsed_s: f64,
    distance_km: Option<f64>,
    kcal: Option<f64>,
    avg_w: Option<f64>,
    max_w: Option<f64>,
    ftp_w: u32,
    zones: [u32; 5],
    est_ftp_w: Option<u32>,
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
    back: bool,
    /// A manual world change: the dwell starts over.
    restart: bool,
    /// Bring up the Weather scene (a world was asked for).
    goto: bool,
    /// Weather's duration ran out with worlds left in its turn.
    world_next: bool,
    /// The display is paused (as of the last tick).
    paused: bool,
    /// The Home scene (and worlds finished) a pause holds while something else has the panel.
    resume: Option<(&'static str, u8)>,
    /// (index, length) of the loop slot showing, set by every pick.
    pos: Option<(u8, u8)>,
    p3: Option<&'static str>,
    /// Revision of the gallery image at the last tick (a new one raises P3).
    gal_rev: Option<u64>,
    /// Set by the Director while a `show` or test card holds the panel: true for Gallery.
    pub held: Option<bool>,
    /// Counts the slots the loop has started.
    turn_n: u64,
    /// What has the Gallery on screen.
    gal_air: Option<GalAir>,
    /// Row of `gallery_order` on the Gallery, and where the next turn starts looking.
    gal_at: Option<usize>,
    gal_from: usize,
    /// The order `gal_from` indexes.
    gal_order: Vec<LwGalleryRow>,
    /// The printer was printing at the last tick (starting a print raises P3).
    printing: bool,
    ride: RideAcc,
    summary: Option<RideSummary>,
    /// The summary card shows until this.
    sum_until: Option<Instant>,
    /// Last valid FTP estimate; survives a new ride and short rides.
    est_ftp: Option<u32>,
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

#[derive(Clone, Copy, PartialEq)]
enum GalAir {
    Turn(u64),
    Show,
}

/// An enabled row with a photo to show now.
fn row_ready(r: &LwGalleryRow, img: &ImageStore) -> bool {
    r.enabled
        && match &r.id {
            None => img
                .info(ImgSlot::Gallery)
                .is_some_and(|i| Duration::from_secs(i.age_s) <= GALLERY_FRESH),
            Some(id) => img.device_ready(id),
        }
}

/// Whether the Home loop has `scene` switched on.
fn in_loop(inp: &LwInputs, scene: &str) -> bool {
    inp.settings
        .home_loop
        .iter()
        .any(|e| e.scene == scene && e.enabled)
}

/// Where the row at `from` of `old` is in `new`: the same photo (the one nearest its old place,
/// the later one on a tie), else the first row after it that is still there.
fn refind(old: &[LwGalleryRow], from: usize, new: &[LwGalleryRow]) -> usize {
    (0..old.len())
        .map(|k| (from + k) % old.len())
        .find_map(|i| {
            (0..new.len())
                .filter(|j| new[*j].id == old[i].id)
                .min_by_key(|j| (j.abs_diff(i), *j < i))
        })
        .unwrap_or(0)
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
            back: false,
            restart: false,
            goto: false,
            world_next: false,
            paused: false,
            resume: None,
            pos: None,
            p3: None,
            gal_rev: None,
            held: None,
            turn_n: 0,
            gal_air: None,
            gal_at: None,
            gal_from: 0,
            gal_order: Vec::new(),
            printing: false,
            ride: RideAcc::default(),
            summary: None,
            sum_until: None,
            est_ftp: None,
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

    /// Puts a photo-order row on the Gallery and asks for the device photo after it. With `keep`
    /// the photo showing stays while an enabled row still has it.
    fn gallery_select(&mut self, inp: &LwInputs, keep: bool) {
        let rows = &inp.settings.gallery_order;
        let img = &inp.data.images.0;
        let n = rows.len();
        if self.gal_order != *rows {
            if !self.gal_order.is_empty() {
                self.gal_from = refind(&self.gal_order, self.gal_from, rows);
                // The showing row moves too, or a repeated row resumes from the wrong one.
                self.gal_at = self.gal_at.map(|i| refind(&self.gal_order, i, rows));
            }
            self.gal_order.clone_from(rows);
        }
        let kept = keep.then(|| img.shown_row()).flatten().and_then(|cur| {
            let same = |i: &usize| rows[*i].id == cur && row_ready(&rows[*i], img);
            self.gal_at
                .filter(|i| *i < n && same(i))
                .or_else(|| (0..n).find(same))
        });
        let from = self.gal_from % n.max(1);
        let at = kept.or_else(|| {
            (0..n)
                .map(|k| (from + k) % n)
                .find(|i| row_ready(&rows[*i], img))
        });
        img.gallery_show(at.map(|i| match &rows[i].id {
            Some(id) => GalRow::Device(id),
            None => GalRow::Mosaic,
        }));
        self.gal_at = at;
        let start = match (self.gal_air, at) {
            (Some(_), Some(i)) => i + 1,
            _ => from,
        };
        let next = (0..n)
            .map(|k| &rows[(start + k) % n])
            .filter(|r| r.enabled)
            .filter_map(|r| r.id.as_deref())
            .find(|id| !img.device_failed(id));
        if let Some(id) = next {
            img.want_device(id);
        }
    }

    /// Follows the Gallery on and off screen: the end of a loop turn moves to the next row.
    fn gallery_air(&mut self, inp: &LwInputs, scene: &str) {
        let air = match self.held {
            Some(true) => Some(GalAir::Show),
            Some(false) => None,
            None => (scene == "gallery").then_some(GalAir::Turn(self.turn_n)),
        };
        if air == self.gal_air {
            return;
        }
        let ended = matches!(self.gal_air, Some(GalAir::Turn(_))) && air != Some(GalAir::Show);
        if ended {
            if let Some(i) = self.gal_at {
                self.gal_from = i + 1;
            }
        }
        self.gal_air = air;
        self.gallery_select(inp, air.is_some() && !ended);
    }

    /// P3 hook: shows `scene` for 10 s as the next Home scene.
    pub fn insert_next(&mut self, scene: &'static str) {
        self.p3 = Some(scene);
    }

    /// Ends the current loop slot (`next_scene`); a loop of one scene ignores it.
    pub fn next(&mut self) {
        self.skip = true;
        self.back = false;
    }

    /// Goes back one loop slot (wrapping); during a P3 insert it replays the slot it interrupted.
    /// A loop of one scene ignores it.
    pub fn prev(&mut self) {
        self.back = true;
        self.skip = false;
    }

    /// The showing slot gets its full time again.
    pub fn restart(&mut self) {
        self.restart = true;
    }

    /// Brings up the loop's Weather slot; a loop without one shows it as a P3 insert.
    pub fn goto_weather(&mut self) {
        self.goto = true;
        self.skip = false;
        self.back = false;
    }

    /// Whether a Home or Laundry loop is running.
    pub fn looping(&self) -> bool {
        self.cur.is_some()
    }

    /// (index, length) of the loop slot showing.
    pub fn pos(&self) -> Option<(u8, u8)> {
        self.pos
    }

    /// Forgets the loop position (a hold or a card ended it); the next loop starts at its first scene.
    pub fn reset_loop(&mut self) {
        self.keep_place();
        self.kind = None;
        self.cur = None;
        self.skip = false;
        self.back = false;
        self.restart = false;
        self.goto = false;
        self.pos = None;
    }

    /// Remembers where a paused Home loop stood before it is dropped.
    fn keep_place(&mut self) {
        if self.paused && self.kind == Some(LoopKind::Home) && self.resume.is_none() {
            let at = self.cur.as_ref().filter(|c| !c.p3);
            self.resume = at.map(|c| (c.id, c.rep));
        }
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
            "ride" => d.ride(now).is_some(),
            "ridesum" => self.summary.is_some(),
            _ => true,
        }
    }

    /// A ride is on: the block is fresh and says `active`.
    pub fn ride_active(&self) -> bool {
        self.ride.active
    }

    /// Estimated FTP of the current or last ride, watts.
    pub fn est_ftp_w(&self) -> Option<u32> {
        self.est_ftp
    }

    fn summary_showing(&self, now: Instant) -> bool {
        self.sum_until.is_some_and(|u| now < u)
    }

    /// Elapsed ride seconds: from `started` when it is no earlier than 120 s before our rising
    /// edge and not in the future (a stale or never-reset value is ignored), else from the unit's
    /// own rising edge.
    fn ride_elapsed(&self, now: Instant, wall: &Wall) -> f64 {
        let own = self
            .ride
            .rise
            .map_or(0.0, |r| now.saturating_duration_since(r).as_secs_f64());
        match self.ride.started {
            Some(s) if s as f64 >= self.ride.rise_utc - 120.0 && s as f64 <= wall.utc_s => {
                wall.utc_s - s as f64
            }
            _ => own,
        }
    }

    /// Samples the bike once a second and tracks the rising and falling edges of `active`.
    fn update_ride(&mut self, now: Instant, wall: &Wall, inp: &LwInputs) {
        let blk = inp.data.ride(now);
        let active = blk.is_some_and(|r| r.active == Some(true));
        let ftp = inp.settings.ride.ftp_w;
        if active && !self.ride.active {
            self.ride = RideAcc {
                active: true,
                rise: Some(now),
                rise_utc: wall.utc_s,
                ..RideAcc::default()
            };
            // A rise during the summary returns straight to the HUD.
            self.sum_until = None;
        }
        if let (true, Some(r)) = (active, blk) {
            self.ride.started = r.started.as_deref().and_then(parse_rfc3339);
            self.ride.live = Some(r.clone());
            self.ride.elapsed = self.ride_elapsed(now, wall);
            let due = self.ride.next.is_none_or(|n| now >= n);
            if due {
                let base = self
                    .ride
                    .next
                    .filter(|n| now < *n + Duration::from_secs(1))
                    .unwrap_or(now);
                self.ride.next = Some(base + Duration::from_secs(1));
                // No reading: no sample (it must not drag the average, zones or the window).
                if let Some(w) = r.watts {
                    self.ride.sample(w, f64::from(ftp));
                    if let Some(e) = self.ride.est_ftp() {
                        self.est_ftp = Some(e);
                    }
                }
            }
        } else if self.ride.active {
            // Falling edge, or the block went stale mid-ride. The finals ride on the falling block.
            let live = self.ride.live.take().unwrap_or_default();
            let n = f64::from(self.ride.n);
            self.summary = Some(RideSummary {
                elapsed_s: self.ride.elapsed,
                distance_km: blk.and_then(|b| b.distance_km).or(live.distance_km),
                kcal: blk.and_then(|b| b.kcal).or(live.kcal),
                avg_w: (self.ride.n > 0).then_some(self.ride.sum / n),
                max_w: if self.ride.n > 0 {
                    Some(self.ride.max)
                } else {
                    live.peak_w
                },
                ftp_w: ftp,
                zones: self.ride.zones,
                est_ftp_w: self.ride.est_ftp(),
            });
            self.sum_until = Some(now + Duration::from_secs(RIDE_SUM_S));
            self.ride.active = false;
        } else if let (true, Some(b), Some(s)) =
            (self.summary_showing(now), blk, self.summary.as_mut())
        {
            // Finals that land just after the falling edge still make the card.
            s.distance_km = b.distance_km.or(s.distance_km);
            s.kcal = b.kcal.or(s.kcal);
        }
    }

    /// The HUD view from the live block and the accumulator; dashes while there is none.
    pub fn ride_view(&self, now: Instant, wall: &Wall, inp: &LwInputs, imperial: bool) -> RideView {
        let ftp = inp.settings.ride.ftp_w;
        let mut v = RideView::empty(ftp, imperial);
        if let Some(r) = inp.data.ride(now) {
            v.watts = r.watts;
            v.cadence_rpm = r.cadence_rpm;
            v.speed_kph = r.speed_kph;
        }
        if self.ride.active {
            v.elapsed_s = Some(self.ride_elapsed(now, wall));
            v.hist = self.ride.hist.iter().copied().collect();
        }
        v
    }

    /// The last finished ride as a card.
    pub fn ride_sum_view(&self, imperial: bool) -> Option<RideSumView> {
        let s = self.summary.as_ref()?;
        Some(RideSumView {
            elapsed_s: Some(s.elapsed_s),
            distance_km: s.distance_km,
            kcal: s.kcal,
            avg_w: s.avg_w,
            max_w: s.max_w,
            ftp_w: s.ftp_w,
            zones: s.zones,
            est_ftp_w: s.est_ftp_w.filter(|_| s.elapsed_s >= FTP_WIN as f64),
            imperial,
        })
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
                // Order, on/off and seconds come from the Home loop settings.
                let cfg = &inp.settings.home_loop;
                let mut v: Vec<Slot> = Vec::new();
                for (i, e) in cfg.iter().enumerate() {
                    if !e.enabled {
                        continue;
                    }
                    let (id, ok) = match e.scene.as_str() {
                        "weather" => ("weather", true),
                        "almanac" => ("almanac", self.alm_ok),
                        "now_playing" => {
                            ("nowplaying", self.available("nowplaying", now, wall, inp))
                        }
                        "calendar" => ("calendar", self.available("calendar", now, wall, inp)),
                        "energy" => ("energy", self.available("energy", now, wall, inp)),
                        "gallery" => ("gallery", self.available("gallery", now, wall, inp)),
                        "printer" => ("printer", self.available("printer", now, wall, inp)),
                        "vacuum" => ("vacuum", self.available("vacuum", now, wall, inp)),
                        "air" => ("air", self.available("air", now, wall, inp)),
                        _ => continue,
                    };
                    if !ok {
                        continue;
                    }
                    let ord = u8::try_from(i * 2).unwrap_or(u8::MAX - 1);
                    v.push(s(id, u64::from(e.duration_s), ord));
                }
                if self.available("digest", now, wall, inp) {
                    v.push(s("digest", COND_S, u8::MAX));
                }
                if v.is_empty() {
                    // Nothing configured is available: Weather always can be built.
                    v.push(s("weather", WEATHER_S + ALMANAC_S, 0));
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
    fn pick(
        &mut self,
        now: Instant,
        kind: LoopKind,
        slots: &[Slot],
        // False ends a P3 insert showing that scene.
        allowed: impl Fn(&str) -> bool,
        // Times Weather's duration runs before the loop moves on.
        reps: u8,
    ) -> (&'static str, bool) {
        let mut started = false;
        if self.kind != Some(kind) {
            self.keep_place();
            self.kind = Some(kind);
            self.cur = None;
        }
        let first = &slots[0];
        let len = u8::try_from(slots.len()).unwrap_or(u8::MAX);
        self.pos = Some((0, len));
        let restart = std::mem::take(&mut self.restart);
        if std::mem::take(&mut self.goto) {
            let at = self.cur.as_ref().map_or(0, |c| c.ord);
            let there = self.cur.as_ref().is_some_and(|c| c.id == "weather");
            if !there {
                // An insert inside a row keeps the row's count.
                let rep = self.cur.as_ref().filter(|c| c.p3).map_or(0, |c| c.rep);
                let slot = slots.iter().find(|x| x.id == "weather");
                self.cur = Some(Cur {
                    p3: slot.is_none(),
                    wrapped: false,
                    id: "weather",
                    ord: slot.map_or(at, |x| x.ord),
                    start: now,
                    rep,
                });
                self.turn_n += 1;
            }
        }
        let Some(mut cur) = self.cur.take() else {
            self.back = false;
            // Still paused: back to the scene it holds, without a new loop.
            if kind == LoopKind::Home {
                let held = self.resume.take().and_then(|(id, rep)| {
                    let i = slots.iter().position(|x| x.id == id)?;
                    Some((i, rep))
                });
                if let Some((i, rep)) = held {
                    let x = &slots[i];
                    self.turn_n += 1;
                    self.pos = Some((u8::try_from(i).unwrap_or(u8::MAX), len));
                    self.cur = Some(Cur {
                        p3: false,
                        wrapped: false,
                        id: x.id,
                        ord: x.ord,
                        start: now,
                        rep,
                    });
                    return (x.id, false);
                }
            }
            self.loop_n += 1;
            self.turn_n += 1;
            self.cur = Some(Cur {
                p3: false,
                wrapped: false,
                id: first.id,
                ord: first.ord,
                start: now,
                rep: 0,
            });
            return (first.id, true);
        };
        if restart {
            cur.start = now;
        }
        let entry = cur.start;
        let mut skip = std::mem::take(&mut self.skip) && slots.len() > 1;
        if std::mem::take(&mut self.back) && slots.len() > 1 {
            let t = if cur.p3 {
                slots.iter().find(|x| x.ord == cur.ord)
            } else {
                None
            };
            let lower = t
                .is_none()
                .then(|| slots.iter().rev().find(|x| x.ord < cur.ord));
            let wrapped = matches!(lower, Some(None));
            let t = t.or(lower.flatten()).unwrap_or(&slots[slots.len() - 1]);
            cur = Cur {
                p3: false,
                wrapped,
                id: t.id,
                ord: t.ord,
                start: now,
                rep: 0,
            };
            skip = false;
        }
        for _ in 0..64 {
            let dur = if cur.p3 {
                allowed(cur.id).then_some(P3_S)
            } else {
                slots.iter().find(|x| x.id == cur.id).map(|x| x.secs)
            };
            let expired =
                dur.is_none_or(|d| now.saturating_duration_since(cur.start).as_secs() >= d);
            if !expired && !skip {
                break;
            }
            if let (Some(d), false, false, "weather") = (dur, skip, cur.p3, cur.id) {
                if cur.rep.saturating_add(1) < reps {
                    cur.rep += 1;
                    cur.start += Duration::from_secs(d);
                    // A waiting insert comes in between two worlds; the row goes on after it.
                    match self.p3.take() {
                        Some(id) => (cur.p3, cur.id) = (true, id),
                        None => self.world_next = true,
                    }
                    continue;
                }
            }
            let start = match (dur, skip) {
                (Some(d), false) => cur.start + Duration::from_secs(d),
                _ => now,
            };
            skip = false;
            if cur.p3 && cur.rep > 0 {
                (cur.p3, cur.id, cur.start) = (false, "weather", start);
                self.world_next = true;
                continue;
            }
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
                    wrapped: false,
                    id,
                    ord: cur.ord,
                    start,
                    rep: 0,
                },
                None => match slots.iter().find(|x| x.ord > cur.ord) {
                    Some(x) => Cur {
                        p3: false,
                        wrapped: false,
                        id: x.id,
                        ord: x.ord,
                        start,
                        rep: 0,
                    },
                    None => {
                        if !cur.wrapped {
                            self.loop_n += 1;
                            started = true;
                        }
                        Cur {
                            p3: false,
                            wrapped: false,
                            id: first.id,
                            ord: first.ord,
                            start,
                            rep: 0,
                        }
                    }
                },
            };
        }
        if cur.start != entry {
            self.turn_n += 1;
        }
        let id = cur.id;
        let idx = slots.iter().position(|x| x.ord == cur.ord).unwrap_or(0);
        self.pos = Some((u8::try_from(idx).unwrap_or(u8::MAX), len));
        self.cur = Some(cur);
        (id, started)
    }

    /// Pushes the current scene's start forward, so its dwell does not run.
    pub fn hold(&mut self, d: Duration) {
        if let Some(c) = &mut self.cur {
            c.start += d;
        }
    }

    /// One scheduling step. `mode` carries the pin (`LwMode::Playlist`) or a test card.
    pub fn tick(&mut self, now: Instant, wall: &Wall, inp: &LwInputs, mode: &LwMode) -> Plan {
        self.paused = inp.paused;
        if !inp.paused {
            self.resume = None;
        }
        self.update_washer(now, wall, inp);
        self.update_hist(now, wall, inp);
        self.update_ride(now, wall, inp);
        self.gallery_select(inp, self.gal_air.is_some());
        // A new Mosaic photo jumps the queue only while the order is Mosaic alone.
        let order = &inp.settings.gallery_order;
        let mosaic_only =
            order.iter().any(|r| r.enabled) && order.iter().all(|r| !r.enabled || r.id.is_none());
        let jump = mosaic_only && in_loop(inp, "gallery");
        let gal = inp
            .data
            .images
            .0
            .info(ImgSlot::Gallery)
            .filter(|i| Duration::from_secs(i.age_s) <= GALLERY_FRESH)
            .map(|i| i.rev);
        if jump && gal.is_some() && gal != self.gal_rev {
            self.insert_next("gallery");
        } else if (!jump || gal.is_none()) && self.p3 == Some("gallery") {
            self.p3 = None;
        }
        self.gal_rev = gal;
        let printing = inp
            .data
            .printer(now)
            .is_some_and(|p| p.state.as_deref() == Some("printing"));
        let print_on = in_loop(inp, "printer");
        if printing && !self.printing && print_on {
            self.insert_next("printer");
        } else if (!printing || !print_on) && self.p3 == Some("printer") {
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

        // P2 playlist choice: Ride > Laundry > Night > Home.
        let ride_show = self.ride.active || self.summary_showing(now);
        let dryer_run = inp.data.dryer(now).is_some_and(|d| d.running == Some(true));
        let laundry_live = matches!(self.wstate, WasherState::Detecting | WasherState::Running)
            || dryer_run
            || (self.wstate == WasherState::Done && !night_win);
        enum P2 {
            Ride,
            Laundry,
            Night,
            Home,
        }
        let p2 = match pin {
            LwPlaylist::Auto if ride_show => P2::Ride,
            LwPlaylist::Ride => P2::Ride,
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
            P2::Ride => {
                self.reset_loop();
                // The HUD while riding; else the last summary (pinned), or the HUD with dashes.
                if self.ride.active || self.summary.is_none() {
                    "ride"
                } else {
                    "ridesum"
                }
            }
            P2::Home | P2::Laundry if card => {
                self.skip = false;
                self.back = false;
                "weather"
            }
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
                let allowed = |id: &str| !matches!(id, "gallery" | "printer") || in_loop(inp, id);
                let rot = &inp.settings.rotation;
                let reps = match (kind, rot.mode) {
                    (LoopKind::Home, LwRotationMode::RandomLoop) => rot.worlds_in_a_row,
                    _ => 1,
                };
                let (id, st) = self.pick(now, kind, &slots.1, allowed, reps);
                self.slots_cache = Some(slots);
                loop_start = st;
                id
            }
        };
        self.gallery_air(inp, scene);
        let night = scene == "night";
        let ride = matches!(scene, "ride" | "ridesum");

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
        let eligible = !p1.is_empty() && self.tk.is_none() && !night && !ride && !card;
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
            world_next: std::mem::take(&mut self.world_next),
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
    use crate::lw::image::Slot as ImgSlot;
    use crate::lw::TimeStatus;
    use crate::models::{LwGalleryRow, LwRotationMode, LwSettings};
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
            paused: false,
            paused_until: None,
            show_until: None,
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

    #[test]
    fn hold_keeps_the_scene_and_position_past_its_dwell() {
        let t0 = Instant::now();
        let w = wall(12);
        let i = inp(&LwSnapshot::default(), t0);
        let run = |held: bool| {
            let mut s = Sched::new();
            s.alm_ok = true;
            assert_eq!(s.tick(t0, &w, &i, &AUTO).base.scene, "weather");
            let first = s.pos();
            if held {
                s.hold(Duration::from_secs(25));
            }
            let scene = s.tick(at(t0, 25.0), &w, &i, &AUTO).base.scene;
            (first, s.pos(), scene)
        };
        let (first, pos, scene) = run(true);
        assert_eq!((pos, scene), (first, "weather"), "held: nothing moves");
        let (_, pos, scene) = run(false);
        assert_ne!(
            (pos, scene),
            (first, "weather"),
            "not held: the loop moves on"
        );
    }

    #[test]
    fn prev_goes_back_wraps_and_replays_after_p3() {
        let t0 = Instant::now();
        let w = wall(12);
        let i = inp(&LwSnapshot::default(), t0);
        let mut s = Sched::new();
        s.alm_ok = true;
        assert_eq!(s.tick(t0, &w, &i, &AUTO).base.scene, "weather");
        assert_eq!(s.pos().map(|p| p.0), Some(0));
        let n = s.pos().unwrap().1;
        s.prev();
        let last = s.tick(at(t0, 1.0), &w, &i, &AUTO).base.scene;
        assert_ne!(last, "weather");
        assert_eq!(s.pos(), Some((n - 1, n)));
        s.next();
        assert_eq!(s.tick(at(t0, 2.0), &w, &i, &AUTO).base.scene, "weather");
        s.next();
        assert_eq!(s.tick(at(t0, 3.0), &w, &i, &AUTO).base.scene, "almanac");
        // P3 insert, then prev replays the slot it interrupted.
        s.insert_next("calendar");
        s.next();
        assert_eq!(s.tick(at(t0, 4.0), &w, &i, &AUTO).base.scene, "calendar");
        s.prev();
        assert_eq!(s.tick(at(t0, 5.0), &w, &i, &AUTO).base.scene, "almanac");
    }

    #[test]
    fn prev_wrap_does_not_start_a_loop_and_cards_drop_stale_presses() {
        let t0 = Instant::now();
        let w = wall(12);
        let i = inp(&LwSnapshot::default(), t0);
        let mut s = Sched::new();
        s.alm_ok = true;
        s.tick(t0, &w, &i, &AUTO);
        s.prev();
        let p = s.tick(at(t0, 1.0), &w, &i, &AUTO);
        assert_ne!(p.base.scene, "weather");
        // The wrapped slot ends: back to the first scene, but no loop boundary.
        let p = s.tick(at(t0, 30.0), &w, &i, &AUTO);
        assert_eq!(p.base.scene, "weather");
        assert!(!p.loop_start);
        // A press made while a test card shows is dropped.
        let card = LwMode::TestCard {
            id: "seam".into(),
            until: at(t0, 1000.0),
        };
        s.next();
        s.tick(at(t0, 31.0), &w, &i, &card);
        assert!(!s.skip && !s.back);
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

    fn set_scene(i: &mut LwInputs, name: &str, on: bool) {
        let e = i.settings.home_loop.iter_mut().find(|e| e.scene == name);
        e.unwrap().enabled = on;
    }

    fn runs(s: &mut Sched, t0: Instant, i: &LwInputs, secs: u32) -> Vec<(&'static str, u32)> {
        let mut seen: Vec<(&str, u32)> = Vec::new();
        for k in 0..secs {
            let id = scene_at(s, t0, i, f64::from(k));
            match seen.last_mut() {
                Some((x, n)) if *x == id => *n += 1,
                _ => seen.push((id, 1)),
            }
        }
        seen
    }

    #[test]
    fn now_playing_shows_in_its_place_for_its_seconds() {
        let t0 = Instant::now();
        let mut snap = media("playing");
        snap.energy = Some(Some(LwEnergy {
            house_w: Some(500.0),
            ..LwEnergy::default()
        }));
        let mut i = inp(&snap, t0);
        // Default place: after Gallery (none here), so after Energy, once per loop.
        assert_eq!(
            runs(&mut Sched::new(), t0, &i, 68),
            [
                ("weather", 20),
                ("energy", 12),
                ("nowplaying", 15),
                ("weather", 20),
                ("energy", 1)
            ]
        );
        // Moved to the front with its own duration.
        let k = i
            .settings
            .home_loop
            .iter()
            .position(|e| e.scene == "now_playing")
            .unwrap();
        let mut e = i.settings.home_loop.remove(k);
        e.duration_s = 6;
        i.settings.home_loop.insert(0, e);
        assert_eq!(
            runs(&mut Sched::new(), t0, &i, 27),
            [("nowplaying", 6), ("weather", 20), ("energy", 1)]
        );
        set_scene(&mut i, "now_playing", false);
        let seen = runs(&mut Sched::new(), t0, &i, 90);
        assert!(seen.iter().all(|x| x.0 != "nowplaying"));
        // Paused: not in the loop.
        let i = inp(&media("paused"), t0);
        let seen = runs(&mut Sched::new(), t0, &i, 90);
        assert!(seen.iter().all(|x| x.0 != "nowplaying"));
    }

    #[test]
    fn music_start_does_not_jump_the_queue() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        s.alm_ok = true;
        let idle = inp(&LwSnapshot::default(), t0);
        assert_eq!(scene_at(&mut s, t0, &idle, 0.0), "weather");
        let play = inp(&media("playing"), at(t0, 5.0));
        assert_eq!(scene_at(&mut s, t0, &play, 5.0), "weather");
        assert_eq!(scene_at(&mut s, t0, &play, 21.0), "almanac");
    }

    #[test]
    fn a_new_photo_with_gallery_off_never_shows_it() {
        let t0 = Instant::now();
        let mut i = inp(&LwSnapshot::default(), t0);
        set_scene(&mut i, "gallery", false);
        let mut s = Sched::new();
        assert_eq!(scene_at(&mut s, t0, &i, 0.0), "weather");
        i.data.images.0.install_gallery(photo());
        for k in 1..70 {
            assert_ne!(scene_at(&mut s, t0, &i, f64::from(k)), "gallery");
        }
        // Turning it on later does not replay the old photo as an insert.
        set_scene(&mut i, "gallery", true);
        i.rev += 1;
        scene_at(&mut s, t0, &i, 70.0);
        assert_eq!(s.p3, None);
    }

    #[test]
    fn switching_a_scene_off_ends_its_insert() {
        for name in ["gallery", "printer"] {
            let t0 = Instant::now();
            let mut snap = LwSnapshot::default();
            snap.calendar = Some(Some(cal()));
            let idle = inp(&snap, t0);
            let mut s = Sched::new();
            assert_eq!(scene_at(&mut s, t0, &idle, 0.0), "weather");
            if name == "printer" {
                snap.printer = printer("printing").printer;
            }
            let mut i = inp(&snap, at(t0, 5.0));
            if name == "gallery" {
                i.data.images.0.install_gallery(photo());
            }
            scene_at(&mut s, t0, &i, 5.0);
            // Queued, then switched off: dropped.
            assert_eq!(s.p3, Some(name));
            assert_eq!(scene_at(&mut s, t0, &i, 21.0), name);
            set_scene(&mut i, name, false);
            i.rev += 1;
            assert_eq!(scene_at(&mut s, t0, &i, 23.0), "calendar", "{name}");
        }
        // Switched off while still queued.
        let t0 = Instant::now();
        let mut s = Sched::new();
        let idle = inp(&LwSnapshot::default(), t0);
        scene_at(&mut s, t0, &idle, 0.0);
        let mut i = inp(&printer("printing"), at(t0, 1.0));
        scene_at(&mut s, t0, &i, 1.0);
        assert_eq!(s.p3, Some("printer"));
        set_scene(&mut i, "printer", false);
        i.rev += 1;
        scene_at(&mut s, t0, &i, 2.0);
        assert_eq!(s.p3, None);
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
        s.gal_rev = i.data.images.0.info(super::ImgSlot::Gallery).map(|x| x.rev);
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

    fn rows(v: &[&str]) -> Vec<LwGalleryRow> {
        v.iter()
            .map(|r| match *r {
                "M" => LwGalleryRow::mosaic(),
                id => LwGalleryRow::media(id),
            })
            .collect()
    }

    /// Stands in for the image worker: files named `bad*` cannot be read.
    fn work(i: &LwInputs) {
        let img = &i.data.images.0;
        if let Some(id) = img.pending_device() {
            if id.starts_with("bad") {
                img.prepare_device(&id, None);
            } else {
                img.install_device(&id, photo());
            }
        }
    }

    /// What the Gallery shows on each of its turns: "M" or the media id. The photo must not
    /// change within a turn.
    fn turns(s: &mut Sched, t0: Instant, i: &LwInputs, secs: std::ops::Range<u32>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut last = None;
        for k in secs {
            let id = scene_at(s, t0, i, f64::from(k));
            if id == "gallery" {
                let img = &i.data.images.0;
                let row = img.shown_row().expect("a row is showing");
                let now = (s.turn_n, row.unwrap_or_else(|| "M".into()));
                match &last {
                    Some((n, r)) if *n == now.0 => assert_eq!(*r, now.1, "t={k}"),
                    _ => out.push(now.1.clone()),
                }
                last = Some(now);
            } else {
                last = None;
            }
            work(i);
        }
        out
    }

    fn gallery_inp(t0: Instant, order: &[&str], mosaic: bool) -> LwInputs {
        let mut i = inp(&LwSnapshot::default(), t0);
        i.settings.gallery_order = rows(order);
        if mosaic {
            i.data.images.0.install_gallery(photo());
        }
        i
    }

    /// Past the first prepare, with the photo from the start not counted as new.
    fn started(i: &LwInputs) -> Sched {
        let mut s = Sched::new();
        s.gal_rev = i.data.images.0.info(ImgSlot::Gallery).map(|x| x.rev);
        s
    }

    #[test]
    fn gallery_turns_follow_the_list_and_wrap() {
        let t0 = Instant::now();
        let i = gallery_inp(t0, &["M", "a", "M", "b"], true);
        let got = turns(&mut started(&i), t0, &i, 0..240);
        assert_eq!(got, ["M", "a", "M", "b", "M", "a"]);
        // Device photos alone, repeated, and with Gallery the only scene.
        let mut i = gallery_inp(t0, &["a", "b", "a", "c"], false);
        for e in &mut i.settings.home_loop {
            e.enabled = e.scene == "gallery";
        }
        let got = turns(&mut started(&i), t0, &i, 1..100);
        assert_eq!(got, ["a", "b", "a", "c", "a"]);
    }

    #[test]
    fn gallery_skips_rows_with_nothing_to_show() {
        let t0 = Instant::now();
        let mut i = gallery_inp(t0, &["M", "a", "bad", "b", "c"], false);
        i.settings.gallery_order[3].enabled = false;
        let got = turns(&mut started(&i), t0, &i, 0..160);
        assert_eq!(got, ["a", "c", "a", "c"]);
        // Nothing usable: Gallery leaves the loop.
        let i = gallery_inp(t0, &["bad1", "bad2"], true);
        assert!(turns(&mut started(&i), t0, &i, 0..100).is_empty());
        let mut i = gallery_inp(t0, &["M"], true);
        i.settings.gallery_order[0].enabled = false;
        assert!(turns(&mut started(&i), t0, &i, 0..100).is_empty());
    }

    #[test]
    fn a_new_mosaic_photo_does_not_break_the_order() {
        let t0 = Instant::now();
        let i = gallery_inp(t0, &["a", "M"], true);
        let mut s = started(&i);
        // Turn one (a) starts at 20 s; Mosaic sends a photo during it.
        assert_eq!(turns(&mut s, t0, &i, 0..25), ["a"]);
        let rev = i.data.images.0.gallery_shown().unwrap().0;
        i.data.images.0.install_gallery(photo());
        assert_eq!(scene_at(&mut s, t0, &i, 25.0), "gallery");
        assert_eq!(s.p3, None);
        assert_eq!(i.data.images.0.gallery_shown().unwrap().0, rev);
        assert_eq!(turns(&mut s, t0, &i, 26..100), ["a", "M"]);
    }

    #[test]
    fn a_row_added_above_keeps_the_place_of_the_repeated_row_showing() {
        let t0 = Instant::now();
        let mut i = gallery_inp(t0, &["M", "a", "M", "b"], true);
        let mut s = started(&i);
        assert_eq!(turns(&mut s, t0, &i, 0..105), ["M", "a", "M"]);
        // Mid-way through the second Mosaic turn.
        i.settings.gallery_order = rows(&["x", "M", "a", "M", "b"]);
        i.rev += 1;
        work(&i);
        let next = turns(&mut s, t0, &i, 105..160);
        assert_eq!(next.last().map(String::as_str), Some("b"), "{next:?}");
    }

    #[test]
    fn a_removed_row_stops_showing_and_the_position_survives_edits() {
        let t0 = Instant::now();
        let mut i = gallery_inp(t0, &["a", "b", "c"], false);
        let mut s = started(&i);
        assert_eq!(turns(&mut s, t0, &i, 0..25), ["a"]);
        // Reordered mid-turn: the photo stays.
        i.settings.gallery_order = rows(&["b", "a", "c"]);
        i.rev += 1;
        scene_at(&mut s, t0, &i, 25.0);
        assert_eq!(i.data.images.0.shown_row(), Some(Some("a".into())));
        // Its row removed: another shows at once.
        i.settings.gallery_order = rows(&["b", "c"]);
        i.rev += 1;
        work(&i);
        assert_eq!(scene_at(&mut s, t0, &i, 26.0), "gallery");
        assert_ne!(i.data.images.0.shown_row(), Some(Some("a".into())));
    }

    /// (order, seconds watched: one turn or two, edited order, rows seen next)
    type Edit = (
        &'static [&'static str],
        u32,
        &'static [&'static str],
        &'static [&'static str],
    );

    #[test]
    fn editing_the_order_between_turns_keeps_the_next_row() {
        let cases: [Edit; 5] = [
            // The row just shown is deleted.
            (&["a", "b", "c"], 45, &["b", "c"], &["b", "c"]),
            // A row is added above.
            (&["a", "b", "c"], 45, &["x", "a", "b", "c"], &["b", "c"]),
            // The next row is removed: the one after it follows.
            (&["a", "b", "c"], 45, &["a", "c"], &["c", "a"]),
            // Repeated rows: the one nearest the old place.
            (
                &["M", "a", "M", "b"],
                85,
                &["x", "M", "a", "M", "b"],
                &["M", "b"],
            ),
            (
                &["x", "M", "a", "M", "b"],
                125,
                &["M", "a", "M", "b"],
                &["M", "b"],
            ),
        ];
        for (n, (order, secs, edited, want)) in cases.into_iter().enumerate() {
            let t0 = Instant::now();
            let mut i = gallery_inp(t0, order, true);
            let mut s = started(&i);
            turns(&mut s, t0, &i, 0..secs);
            i.settings.gallery_order = rows(edited);
            i.rev += 1;
            let got = turns(&mut s, t0, &i, secs..secs + 80);
            assert_eq!(&got[..2], want, "case {n}");
        }
    }

    #[test]
    fn a_show_holds_the_current_row_even_with_gallery_off() {
        let t0 = Instant::now();
        let mut i = gallery_inp(t0, &["a", "b"], false);
        set_scene(&mut i, "gallery", false);
        let mut s = started(&i);
        for k in 0..3 {
            scene_at(&mut s, t0, &i, f64::from(k));
            work(&i);
        }
        assert!(s.available("gallery", at(t0, 3.0), &wall(12), &i));
        s.held = Some(true);
        for k in 3..60 {
            scene_at(&mut s, t0, &i, f64::from(k));
            s.reset_loop();
            work(&i);
            assert_eq!(i.data.images.0.shown_row(), Some(Some("a".into())), "{k}");
        }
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
    fn home_loop_follows_order_enabled_and_seconds() {
        let t0 = Instant::now();
        let w = wall(12);
        let mut snap = LwSnapshot::default();
        snap.energy = Some(Some(LwEnergy {
            house_w: Some(900.0),
            ..LwEnergy::default()
        }));
        let mut i = inp(&snap, t0);
        let hl = &mut i.settings.home_loop;
        // Energy first at 8 s, weather second at 6 s, almanac off.
        let pos = |hl: &Vec<crate::models::LwHomeScene>, n: &str| {
            hl.iter().position(|e| e.scene == n).unwrap()
        };
        let e = hl.remove(pos(hl, "energy"));
        hl.insert(0, e);
        let k = pos(hl, "energy");
        hl[k].duration_s = 8;
        let k = pos(hl, "weather");
        hl[k].duration_s = 6;
        let k = pos(hl, "almanac");
        hl[k].enabled = false;
        let mut s = Sched::new();
        s.alm_ok = true;
        let mut seen: Vec<(&str, u32)> = Vec::new();
        for k in 0..40 {
            let id = s.tick(at(t0, f64::from(k)), &w, &i, &AUTO).base.scene;
            match seen.last_mut() {
                Some((x, n)) if *x == id => *n += 1,
                _ => seen.push((id, 1)),
            }
        }
        assert_eq!(&seen[..3], [("energy", 8), ("weather", 6), ("energy", 8)]);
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
        let end = inp(&snap, at(t0, 25.0));
        scene_at(&mut s, t0, &end, 35.0);
        assert_eq!(s.p3, None);
    }

    fn ride(active: bool, watts: Option<f64>) -> LwSnapshot {
        LwSnapshot {
            ride: Some(Some(crate::lw::data::LwRide {
                active: Some(active),
                watts,
                cadence_rpm: Some(90.0),
                speed_kph: Some(30.0),
                distance_km: Some(10.0),
                kcal: Some(100.0),
                ..Default::default()
            })),
            ..LwSnapshot::default()
        }
    }

    /// One tick at `t0 + s` with the block refreshed at that moment.
    fn ride_tick(
        sc: &mut Sched,
        t0: Instant,
        snap: &LwSnapshot,
        s: f64,
        mode: &LwMode,
    ) -> &'static str {
        let i = inp(snap, at(t0, s));
        sc.tick(at(t0, s), &wall(12), &i, mode).base.scene
    }

    #[test]
    fn ride_outranks_laundry_and_night_and_p0_still_preempts() {
        let t0 = Instant::now();
        for h in [12u8, 23] {
            let mut snap = ride(true, Some(200.0));
            snap.washer = washer("running").washer;
            let mut s = Sched::new();
            let i = inp(&snap, t0);
            assert_eq!(s.tick(t0, &wall(h), &i, &AUTO).base.scene, "ride", "{h}");
            // Not active: the usual order again.
            let mut idle = ride(false, None);
            idle.washer = washer("running").washer;
            let mut s = Sched::new();
            let i = inp(&idle, t0);
            assert_eq!(s.tick(t0, &wall(h), &i, &AUTO).base.scene, "washer", "{h}");
        }
        let mut snap = ride(true, Some(200.0));
        snap.house = house(LwHouse {
            alarm: Some("triggered".into()),
            ..LwHouse::default()
        })
        .house;
        let mut s = Sched::new();
        let p = s.tick(t0, &wall(12), &inp(&snap, t0), &AUTO);
        assert_eq!(p.base.scene, "ride");
        assert!(p.takeover.is_some(), "P0 preempts the Ride base");
    }

    #[test]
    fn no_p1_during_ride() {
        let t0 = Instant::now();
        let mut snap = ride(true, Some(200.0));
        snap.house = house(garage(Some("2026-01-01T11:00:00Z"))).house;
        let mut s = Sched::new();
        for k in 0..3 {
            let i = inp(&snap, at(t0, f64::from(k) * 5.0));
            let p = s.tick(at(t0, f64::from(k) * 5.0), &wall(12), &i, &AUTO);
            assert!(p.overlay.is_none() && p.corner.is_none(), "{k}");
        }
        // The same house shows its banner without the ride.
        let mut s = Sched::new();
        let mut off = snap.clone();
        off.ride = None;
        let i = inp(&off, t0);
        assert!(s.tick(t0, &wall(12), &i, &AUTO).overlay.is_some());
    }

    #[test]
    fn falling_edge_shows_the_summary_for_20_s_then_home() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        for k in 0..30 {
            assert_eq!(
                ride_tick(&mut s, t0, &ride(true, Some(150.0)), f64::from(k), &AUTO),
                "ride"
            );
        }
        // The falling block carries the finals.
        let mut fin = ride(false, None);
        if let Some(Some(r)) = &mut fin.ride {
            r.distance_km = Some(12.5);
            r.kcal = Some(321.0);
        }
        assert_eq!(ride_tick(&mut s, t0, &fin, 30.0, &AUTO), "ridesum");
        assert_eq!(ride_tick(&mut s, t0, &fin, 49.0, &AUTO), "ridesum");
        assert_eq!(ride_tick(&mut s, t0, &fin, 50.5, &AUTO), "weather");
        let v = s.ride_sum_view(false).unwrap();
        assert_eq!(
            (v.distance_km, v.kcal, v.avg_w, v.max_w, v.zones),
            (
                Some(12.5),
                Some(321.0),
                Some(150.0),
                Some(150.0),
                [0, 0, 30, 0, 0]
            )
        );
        // 30 s is not 20 minutes: no estimate.
        assert_eq!(v.est_ftp_w, None);
    }

    #[test]
    fn finals_arriving_after_the_falling_edge_update_the_card() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        for k in 0..5 {
            ride_tick(&mut s, t0, &ride(true, Some(150.0)), f64::from(k), &AUTO);
        }
        let mut fin = ride(false, None);
        if let Some(Some(r)) = &mut fin.ride {
            r.distance_km = None;
            r.kcal = None;
        }
        ride_tick(&mut s, t0, &fin, 5.0, &AUTO);
        assert_eq!(s.ride_sum_view(false).unwrap().distance_km, Some(10.0));
        if let Some(Some(r)) = &mut fin.ride {
            r.distance_km = Some(12.5);
            r.kcal = Some(321.0);
        }
        ride_tick(&mut s, t0, &fin, 6.0, &AUTO);
        let v = s.ride_sum_view(false).unwrap();
        assert_eq!((v.distance_km, v.kcal), (Some(12.5), Some(321.0)));
    }

    #[test]
    fn a_stale_block_ends_the_ride_with_the_last_live_values() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        let live = ride(true, Some(100.0));
        for k in 0..5 {
            ride_tick(&mut s, t0, &live, f64::from(k), &AUTO);
        }
        // No refresh for 12 s: the block (10 s TTL) is gone while the ride was active.
        let i = inp(&live, t0 + Duration::from_secs(4));
        let late = at(t0, 20.0);
        assert_eq!(s.tick(late, &wall(12), &i, &AUTO).base.scene, "ridesum");
        let v = s.ride_sum_view(false).unwrap();
        assert_eq!((v.distance_km, v.kcal), (Some(10.0), Some(100.0)));
        let j = inp(&LwSnapshot::default(), late);
        assert_eq!(
            s.tick(at(late, 19.0), &wall(12), &j, &AUTO).base.scene,
            "ridesum"
        );
        assert_eq!(
            s.tick(at(late, 21.0), &wall(12), &j, &AUTO).base.scene,
            "weather"
        );
    }

    #[test]
    fn a_rise_during_the_summary_returns_to_the_hud_and_resets() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        for k in 0..10 {
            ride_tick(&mut s, t0, &ride(true, Some(300.0)), f64::from(k), &AUTO);
        }
        assert_eq!(
            ride_tick(&mut s, t0, &ride(false, None), 10.0, &AUTO),
            "ridesum"
        );
        assert_eq!(
            ride_tick(&mut s, t0, &ride(true, Some(100.0)), 12.0, &AUTO),
            "ride"
        );
        // And it stays on the HUD; the accumulator started over.
        assert_eq!(
            ride_tick(&mut s, t0, &ride(true, Some(100.0)), 14.0, &AUTO),
            "ride"
        );
        assert_eq!(s.ride.n, 2);
        assert_eq!(s.ride.max, 100.0);
    }

    #[test]
    fn zone_seconds_and_average_at_ftp_200() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        // 100 (Z1), 120 (Z2), 160 (Z3), 200 (Z4), 230 (Z5): one second each, twice.
        let mut k = 0.0;
        for _ in 0..2 {
            for w in [100.0, 120.0, 160.0, 200.0, 230.0] {
                ride_tick(&mut s, t0, &ride(true, Some(w)), k, &AUTO);
                k += 1.0;
            }
        }
        ride_tick(&mut s, t0, &ride(false, None), k, &AUTO);
        let v = s.ride_sum_view(false).unwrap();
        assert_eq!(v.zones, [2, 2, 2, 2, 2]);
        assert_eq!((v.avg_w, v.max_w), (Some(162.0), Some(230.0)));
        assert_eq!(v.ftp_w, 200);
    }

    #[test]
    fn est_ftp_is_the_best_20_minute_average_times_95_percent_and_never_partial() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        // 1199 s at 220 W: not yet 20 minutes, so no estimate.
        for k in 0..1199 {
            ride_tick(&mut s, t0, &ride(true, Some(220.0)), f64::from(k), &AUTO);
        }
        assert_eq!(s.est_ftp_w(), None);
        ride_tick(&mut s, t0, &ride(true, Some(220.0)), 1199.0, &AUTO);
        assert_eq!(s.est_ftp_w(), Some(209));
        // A harder stretch raises the best window; an easier one never lowers it.
        for k in 1200..1500 {
            ride_tick(&mut s, t0, &ride(true, Some(300.0)), f64::from(k), &AUTO);
        }
        let hard = s.est_ftp_w().unwrap();
        assert!(hard > 209);
        for k in 1500..2800 {
            ride_tick(&mut s, t0, &ride(true, Some(100.0)), f64::from(k), &AUTO);
        }
        assert_eq!(s.est_ftp_w(), Some(hard));
        // It survives the end of the ride and shows on the summary card.
        ride_tick(&mut s, t0, &ride(false, None), 2800.0, &AUTO);
        assert_eq!(s.est_ftp_w(), Some(hard));
        assert_eq!(s.ride_sum_view(false).unwrap().est_ftp_w, Some(hard));
        // The next ride keeps the last valid estimate until it produces a new one.
        ride_tick(&mut s, t0, &ride(true, Some(100.0)), 2801.0, &AUTO);
        assert_eq!(s.est_ftp_w(), Some(hard));
        ride_tick(&mut s, t0, &ride(false, None), 2802.0, &AUTO);
        assert_eq!(s.ride_sum_view(false).unwrap().est_ftp_w, None);
        assert_eq!(s.est_ftp_w(), Some(hard), "a short ride does not clear it");
    }

    #[test]
    fn a_missing_power_reading_is_not_sampled() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        ride_tick(&mut s, t0, &ride(true, Some(200.0)), 0.0, &AUTO);
        for k in 1..6 {
            ride_tick(&mut s, t0, &ride(true, None), f64::from(k), &AUTO);
        }
        ride_tick(&mut s, t0, &ride(true, Some(100.0)), 6.0, &AUTO);
        assert_eq!(s.ride.n, 2);
        assert_eq!(s.ride.zones.iter().sum::<u32>(), 2);
        assert_eq!(s.ride.win.len(), 2);
        ride_tick(&mut s, t0, &ride(false, None), 7.0, &AUTO);
        assert_eq!(s.ride_sum_view(false).unwrap().avg_w, Some(150.0));
        // Elapsed kept advancing while nothing was sampled.
        assert_eq!(s.ride.elapsed, 6.0);
    }

    #[test]
    fn night_mode_off_never_enters_night_but_night_force_still_does() {
        let t0 = Instant::now();
        let mut i = inp(&LwSnapshot::default(), t0);
        let mut s = Sched::new();
        assert_eq!(s.tick(t0, &wall(23), &i, &AUTO).base.scene, "night");
        i.settings.night.enabled = false;
        let mut s = Sched::new();
        assert_eq!(s.tick(t0, &wall(23), &i, &AUTO).base.scene, "weather");
        let forced = LwSnapshot {
            night_force: Some(Some(true)),
            ..LwSnapshot::default()
        };
        let mut f = inp(&forced, t0);
        f.settings.night.enabled = false;
        let mut s = Sched::new();
        assert_eq!(s.tick(t0, &wall(12), &f, &AUTO).base.scene, "night");
    }

    #[test]
    fn a_short_ride_has_no_estimate_on_its_card() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        for k in 0..600 {
            ride_tick(&mut s, t0, &ride(true, Some(250.0)), f64::from(k), &AUTO);
        }
        ride_tick(&mut s, t0, &ride(false, None), 600.0, &AUTO);
        assert_eq!(s.ride_sum_view(false).unwrap().est_ftp_w, None);
    }

    #[test]
    fn pinned_ride_shows_the_last_summary_or_the_hud_with_dashes() {
        let t0 = Instant::now();
        let pin = LwMode::Playlist(LwPlaylist::Ride);
        let mut s = Sched::new();
        let idle = LwSnapshot::default();
        assert_eq!(ride_tick(&mut s, t0, &idle, 0.0, &pin), "ride");
        let v = s.ride_view(t0, &wall(12), &inp(&idle, t0), false);
        assert_eq!((v.watts, v.elapsed_s, v.hist.len()), (None, None, 0));
        for k in 1..6 {
            assert_eq!(
                ride_tick(&mut s, t0, &ride(true, Some(150.0)), f64::from(k), &pin),
                "ride"
            );
        }
        ride_tick(&mut s, t0, &ride(false, None), 6.0, &pin);
        // Long after the 20 s: still the summary.
        assert_eq!(ride_tick(&mut s, t0, &idle, 600.0, &pin), "ridesum");
    }

    #[test]
    fn elapsed_trusts_started_only_while_sane_and_falls_back_to_the_rising_edge() {
        let t0 = Instant::now();
        let mut s = Sched::new();
        let mut snap = ride(true, Some(150.0));
        if let Some(Some(r)) = &mut snap.ride {
            // 12:00:00Z is the wall clock and our rising edge: started 60 s earlier is accepted.
            r.started = Some("2026-01-01T11:59:00Z".into());
        }
        let i = inp(&snap, t0);
        s.tick(t0, &wall(12), &i, &AUTO);
        assert_eq!(s.ride_view(t0, &wall(12), &i, false).elapsed_s, Some(60.0));
        // Earlier than 120 s before the rising edge: not trusted (a leftover or a restart).
        let mut s = Sched::new();
        if let Some(Some(r)) = &mut snap.ride {
            r.started = Some("2026-01-01T11:35:00Z".into());
        }
        let i = inp(&snap, t0);
        s.tick(t0, &wall(12), &i, &AUTO);
        assert_eq!(s.ride_view(t0, &wall(12), &i, false).elapsed_s, Some(0.0));
        assert_eq!(
            s.ride.elapsed, 0.0,
            "the summary duration follows the same rule"
        );
        // A `started` from days ago (never reset) is not trusted: the unit's own clock counts.
        let mut s = Sched::new();
        if let Some(Some(r)) = &mut snap.ride {
            r.started = Some("2025-12-20T08:00:00Z".into());
        }
        let i = inp(&snap, t0);
        s.tick(t0, &wall(12), &i, &AUTO);
        let later = at(t0, 7.0);
        let j = inp(&snap, later);
        assert_eq!(
            s.ride_view(later, &wall(12), &j, false).elapsed_s,
            Some(7.0)
        );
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

    #[test]
    fn an_insert_comes_in_between_two_worlds_of_a_row() {
        let t0 = Instant::now();
        let mut i = inp(&LwSnapshot::default(), t0);
        i.settings.rotation.mode = LwRotationMode::RandomLoop;
        i.settings.rotation.worlds_in_a_row = 3;
        for e in &mut i.settings.home_loop {
            e.enabled = e.scene == "weather" || e.scene == "almanac";
            e.duration_s = 10;
        }
        let mut s = Sched::new();
        s.alm_ok = true;
        let m = LwMode::Playlist(LwPlaylist::Home);
        let mut seen = Vec::new();
        for k in 0..52u64 {
            if k == 3 {
                s.insert_next("calendar");
            }
            let p = s.tick(at(t0, k as f64), &wall(12), &i, &m);
            seen.push((p.base.scene, p.world_next));
        }
        let scenes: Vec<_> = seen.iter().step_by(10).map(|x| x.0).collect();
        assert_eq!(
            scenes,
            ["weather", "calendar", "weather", "weather", "almanac", "weather"]
        );
        let next: Vec<_> = (0..seen.len()).filter(|k| seen[*k].1).collect();
        assert_eq!(next, [20, 30]);
    }
}
