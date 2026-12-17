//! Scheduler (design §9): P2 playlist choice, P0/P1 interrupts, loops, strip override.
//! Pure: time is injected; no I/O. Owned by the Director (one `Sched` per Director).
//! TODO(C): implement everything below; the Director calls `tick` once per frame.
//!  - P2 playlist: Ride (stub, never) > Laundry (washer not Idle, dryer running, or done-hold 30 min)
//!    > Night (window or `night_force`) > Home. Pinned `lw-<name>` disables P2 switching.
//!  - Home loop: Weather 20, Almanac 10, Calendar 12, Energy 12, then conditional Air / digest
//!    8-12 s each; skip missing/stale. Laundry loop: washer/dryer/split 30 s, Weather 10 s.
//!  - P0 takeover preempts everything (Night: `bright_k` 0.4). P1 banner 8 s every 60 s; Night:
//!    corner icon + one amber strip LED at 5%; Ride: none. P3: hook only.
//!  - Events pause during takeover and banner (see `Plan::pause_events`).

use super::data::LwData;
use super::scenes::alert::{AlertKind, AlertView};
use super::scenes::banner::{BannerKind, BannerView};
use super::scenes::washer::WasherSm;
use super::{LwInputs, LwMode, Wall};
use std::time::Instant;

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

/// An active interrupt. `since` is when the condition started when known (garage `since`);
/// `None` lets the scheduler stamp first-seen.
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

/// Every active alert from fresh data (stale blocks yield none), P0 first.
/// TODO(C): alarm `triggered`; any leak `wet`; `on_battery_any`; garage open > 10 min; a window
/// open while `hvac_running`; calendar event within 10 min; laundry done.
pub fn alerts(d: &LwData, now: Instant, wall: &Wall, washer: &WasherState) -> Vec<Alert> {
    let _ = (d, now, wall, washer);
    Vec::new()
}

pub fn p0_view(kind: P0Kind, label: &str, since_s: f64) -> AlertView {
    // TODO(C): texts per kind (Alarm / Leak <label> / On battery); `t0` is set at takeover start.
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
    if !label.is_empty() {
        v.line_b = label.to_string();
    }
    v.since_s = since_s;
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
    v.label = label.to_string();
    v.detail = detail.to_string();
    v.dur = super::scenes::banner::SHOW_S;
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

#[derive(Clone, Debug)]
pub struct Plan {
    pub base: Sel,
    /// P1 banner slid over the base.
    pub overlay: Option<BannerView>,
    /// P0 takeover (replaces the base).
    pub takeover: Option<AlertView>,
    pub strip: StripOverride,
    /// Multiplies panel brightness (P0 under Night: 0.4).
    pub bright_k: f32,
    /// World events pause while a takeover or banner shows.
    pub pause_events: bool,
}

pub struct Sched {
    pub washer: WasherSm,
    // TODO(C): loop position, banner cadence, first-seen stamps, done-hold.
}

impl Default for Sched {
    fn default() -> Self {
        Self::new()
    }
}

impl Sched {
    pub fn new() -> Self {
        Sched {
            washer: WasherSm::new(),
        }
    }

    /// One scheduling step. `mode` carries the pin (`LwMode::Playlist`) or a test card.
    pub fn tick(&mut self, now: Instant, wall: &Wall, inp: &LwInputs, mode: &LwMode) -> Plan {
        // TODO(C)
        let _ = (now, wall, inp, mode);
        Plan {
            base: Sel {
                scene: "weather",
                world: None,
                t0: 0.0,
            },
            overlay: None,
            takeover: None,
            strip: StripOverride::None,
            bright_k: 1.0,
            pause_events: false,
        }
    }
}
