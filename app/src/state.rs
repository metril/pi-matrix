//! Shared application state and the event bus feeding WebSocket clients.

use crate::backup::BackupError;
use crate::display::{
    Display, DisplayStatus, Drawable, Notification, NotificationInfo, NotifyError, Source, StepDir,
    StepResult,
};
use crate::engine::{EngineInputs, FrameInputs};
use crate::fanlink::{FanClient, FanStatus};
use crate::library::{LibError, Library, LibraryStore, Page, Playlist, Ref};
use crate::lw::data::{LwData, LwSnapshot};
use crate::lw::image::{Pipeline, Slot};
use crate::lw::mosaic::{Mosaic, MosaicCfg, Opts as MosaicOpts, Status as MosaicStatus};
use crate::lw::time::TimePoller;
use crate::lw::world::{Sky, Tod};
use crate::lw::{LwControl, LwInputs, LwMode, LwPlaylist, LwStatus, TimeStatus};
use crate::media::{MediaError, MediaInfo, MediaStore, Prepared};
use crate::models::{
    check_gallery_order_input, retain_gallery_media, Content, FanSettings, FieldError,
    LwGalleryRow, LwSettings, NetworkSettings, PanelSettings, PanelUpdate, PowerSettings,
    StatsReporting, StripEffect, StripSettings, TelemetrySettings, UpdateSettings, Validate,
};
use crate::pages::MediaSource;
use crate::power::{PowerEstimate, PowerStatus};
use crate::render::Frame;
use crate::settings::{SettingsError, SettingsStore};
use crate::stats::{Stats, StatsReader};
use crate::system::{NetInterface, NetworkStatus};
use crate::update::UpdateStatus;
use axum::extract::ws::Utf8Bytes;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::OnceLock;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use utoipa::ToSchema;

/// Events a subscriber may fall behind by before it must resync.
const QUEUE: usize = 64;

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct FullState {
    pub panel: PanelSettings,
    pub strip: StripSettings,
    pub fans: Option<FanStatus>,
    pub stats: Stats,
    pub power: PowerStatus,
    pub power_settings: PowerSettings,
    pub display: DisplayStatus,
    pub library_revision: u64,
    pub update: UpdateStatus,
    /// Changes on every start of the app; lets clients notice a restart.
    pub boot_id: String,
    pub time: TimeStatus,
    /// Director status; null unless Living Window (or a test card) is running.
    pub lw: Option<LwStatus>,
    /// The `GET /lw/settings` view (Mosaic key redacted).
    pub lw_settings: Option<Value>,
    /// Null until the first read after a start.
    pub network: Option<NetworkStatus>,
    pub lw_live: LwLive,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct LwTrack {
    pub title: String,
    pub artist: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct LwMosaicLive {
    pub connected: bool,
    pub state: String,
    pub last_error: Option<String>,
}

/// The Living Window inputs the web UI shows; the rest is in `GET /lw/state`.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq, Default)]
pub struct LwLive {
    /// Ambient light, in whole lux.
    pub lux: Option<f64>,
    pub media: Option<LwTrack>,
    /// Null while no Mosaic client runs.
    pub mosaic: Option<LwMosaicLive>,
}

/// Wi-Fi signal changes below this many points are not news.
const SIGNAL_STEP: u8 = 5;

/// Keeps the previous signal readings that `new` differs from only slightly.
fn steady_signal(prev: &NetworkStatus, new: &mut NetworkStatus) {
    let keep = |old: Option<u8>, new: &mut Option<u8>| {
        if old
            .zip(*new)
            .is_some_and(|(o, n)| o.abs_diff(n) < SIGNAL_STEP)
        {
            *new = old;
        }
    };
    keep(prev.signal_pct, &mut new.signal_pct);
    for (o, n) in prev.connections.iter().zip(&mut new.connections) {
        keep(o.signal_pct, &mut n.signal_pct);
    }
}

/// Minimum gap between `time` events that differ only in offsets or ages.
const TIME_REPUBLISH: Duration = Duration::from_secs(60);

/// Whether the `time` status key fields differ (these always publish at once).
fn time_key_changed(a: &TimeStatus, b: &TimeStatus) -> bool {
    a.source != b.source
        || a.state != b.state
        || a.synced != b.synced
        || a.server != b.server
        || a.ptp.enabled != b.ptp.enabled
        || a.ptp.available != b.ptp.available
        || a.ptp.state != b.ptp.state
        || a.ptp.port_state != b.ptp.port_state
        || a.ptp.gm_identity != b.ptp.gm_identity
}

/// Whether `new` should be published given the last published status and when it went out.
fn time_due(last: &(TimeStatus, Instant), new: &TimeStatus, now: Instant) -> bool {
    time_key_changed(&last.0, new) || (*new != last.0 && now >= last.1 + TIME_REPUBLISH)
}

/// Built-in Living Window playlists (valid panel content only while enabled).
pub const LW_PLAYLISTS: [&str; 5] = ["lw-auto", "lw-home", "lw-night", "lw-laundry", "lw-ride"];
/// Scenes the Director can show (`POST /lw/control show`).
pub const LW_SCENES: [&str; 15] = [
    "weather",
    "almanac",
    "night",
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
/// Test cards (`POST /lw/control test_card`).
pub const LW_CARDS: [&str; 9] = [
    "seam",
    "floor",
    "palette",
    "sky",
    "fonts",
    "clock",
    "night",
    "strip-map",
    "text_i18n",
];

pub fn is_lw_playlist(id: &str) -> bool {
    LW_PLAYLISTS.contains(&id)
}

fn is_lw_content(c: &Content) -> bool {
    matches!(c, Content::Playlist { id } if is_lw_playlist(id))
}

/// Why `AppState::lw_control` refused.
#[derive(Debug, PartialEq)]
pub enum LwCtlError {
    Disabled,
    Invalid(FieldError),
}

/// What `POST /display/step` moves.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum StepTarget {
    /// Whatever is showing: a notification, a playlist page, or a Living Window world (on the
    /// Weather scene) or scene.
    #[default]
    Auto,
    Page,
    Scene,
    World,
}

/// Result of a manual step.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct StepAck {
    /// What moved: `notification|page|scene|world`.
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playlist: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_index: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_count: Option<u32>,
    /// Id of the notification that was dismissed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notification: Option<u64>,
}

/// Nothing to step (HTTP 409).
#[derive(Debug, PartialEq)]
pub struct StepError;

/// One of the twelve weathers a preview can ask for.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LwSky {
    Clear,
    Partly,
    Windy,
    Cloudy,
    Fog,
    Rain,
    Downpour,
    Hail,
    Sleet,
    Snow,
    Lightning,
    Storm,
}

impl From<LwSky> for Sky {
    fn from(s: LwSky) -> Sky {
        match s {
            LwSky::Clear => Sky::Clear,
            LwSky::Partly => Sky::Partly,
            LwSky::Windy => Sky::Windy,
            LwSky::Cloudy => Sky::Cloudy,
            LwSky::Fog => Sky::Fog,
            LwSky::Rain => Sky::Rain,
            LwSky::Downpour => Sky::Downpour,
            LwSky::Hail => Sky::Hail,
            LwSky::Sleet => Sky::Sleet,
            LwSky::Snow => Sky::Snow,
            LwSky::Lightning => Sky::Lightning,
            LwSky::Storm => Sky::Storm,
        }
    }
}

/// Time of day a preview can ask for.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LwTod {
    Day,
    Dusk,
    Night,
}

impl From<LwTod> for Tod {
    fn from(t: LwTod) -> Tod {
        match t {
            LwTod::Day => Tod::Day,
            LwTod::Dusk => Tod::Dusk,
            LwTod::Night => Tod::Night,
        }
    }
}

/// One-shot Living Window control.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum LwControlReq {
    NextScene,
    /// Previous scene of the Home loop (wraps).
    PrevScene,
    /// Next world of the rotation (a fresh draw; not in `fixed` mode).
    NextWorld,
    /// Back to the previously shown world (up to 8).
    PrevWorld,
    Show {
        scene: String,
        /// 1-3600, default 20
        #[serde(default)]
        hold_s: Option<u32>,
        /// Also switch to this world (weather and almanac scenes).
        #[serde(default)]
        world: Option<String>,
        /// Draw this weather for the hold only (scene `weather`); settings and data are untouched.
        #[serde(default)]
        sky: Option<LwSky>,
        /// Draw this time of day for the hold only (scene `weather`).
        #[serde(default)]
        tod: Option<LwTod>,
    },
    /// Fire an event now: a random one, or `id` (an event id of any world).
    TriggerEvent {
        #[serde(default)]
        id: Option<String>,
    },
    /// Freeze or resume the event scheduler and the running event.
    PauseEvents {
        on: bool,
        /// 1-1440; resume by itself after this long. Ignored when `on` is false.
        #[serde(default)]
        minutes: Option<u32>,
    },
    TestCard {
        id: String,
        /// 1-3600, default 60
        #[serde(default)]
        hold_s: Option<u32>,
    },
    Release,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwControlAck {
    pub seq: u64,
}

/// A test card or `show` holding the panel.
struct LwOvr {
    until: Instant,
    since: Instant,
    /// None = `show` (the Director plays the Auto playlist).
    card: Option<String>,
}

#[derive(Default)]
struct LwRt {
    data: Arc<LwData>,
    rev: u64,
    ovr: Option<LwOvr>,
    seq: u64,
    control: Option<(u64, LwControl)>,
    /// Panel content to restore when Living Window is disabled.
    saved: Option<Content>,
    cached: Option<Arc<LwInputs>>,
    /// Settings revision `cached` was built from.
    cached_srev: u64,
    /// Image decode worker; present only while Living Window is enabled and used.
    pipe: Option<Pipeline>,
    /// Mosaic display client; present only while enabled and fully configured.
    mosaic: Option<Mosaic>,
}

/// Adjacently tagged (`{"type": ..., "data": ...}`) because `Fans` carries an Option.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum Event {
    Full(FullState),
    Panel(PanelSettings),
    Strip(StripSettings),
    Fans(Option<FanStatus>),
    Stats(Stats),
    Power(PowerStatus),
    PowerSettings(PowerSettings),
    Display(DisplayStatus),
    Library {
        revision: u64,
    },
    Update(UpdateStatus),
    /// Same JSON as `GET /lw/time`.
    Time(TimeStatus),
    /// Same JSON as `GET /lw/settings` (Mosaic key redacted).
    LwSettings(Value),
    /// The ride FTP estimate changed.
    LwRide {
        est_ftp_w: Option<u32>,
    },
    /// The Living Window scene, world, playlist or loop position changed; `None` once it
    /// stops running (disabled), so a client drops the last status.
    Lw(Option<LwStatus>),
    /// Same JSON as `GET /system/network`; sent when it changes.
    Network(NetworkStatus),
    /// Light, now playing or the Mosaic client changed.
    LwLive(LwLive),
}

/// Why `AppState::delete_media` failed.
#[derive(Debug, PartialEq)]
pub enum MediaDelete {
    InUse(Vec<String>),
    Media(MediaError),
}

/// One published event, serialized at most once however many sockets send it.
pub struct Msg {
    pub event: Event,
    json: OnceLock<Utf8Bytes>,
}

impl Msg {
    fn new(event: Event) -> Arc<Msg> {
        Arc::new(Msg {
            event,
            json: OnceLock::new(),
        })
    }

    /// The event as a text frame payload (cheap to clone).
    pub fn json(&self) -> Utf8Bytes {
        self.json
            .get_or_init(|| {
                serde_json::to_string(&self.event)
                    .unwrap_or_else(|_| "null".into())
                    .into()
            })
            .clone()
    }
}

/// Receiving end of the bus for synchronous consumers (tests). Closes when it falls behind.
pub struct Subscription {
    inner: Mutex<SubInner>,
}

struct SubInner {
    first: Option<Event>,
    rx: broadcast::Receiver<Arc<Msg>>,
    closed: bool,
}

impl Subscription {
    /// Next event, or None on timeout or when closed.
    pub fn recv_timeout(&self, d: Duration) -> Option<Event> {
        let end = Instant::now() + d;
        loop {
            if let Some(e) = self.next() {
                return Some(e);
            }
            if lock(&self.inner).closed || Instant::now() >= end {
                return None;
            }
            sleep(Duration::from_millis(1));
        }
    }

    fn next(&self) -> Option<Event> {
        let mut g = lock(&self.inner);
        if g.closed {
            return None;
        }
        if let Some(f) = g.first.take() {
            return Some(f);
        }
        match g.rx.try_recv() {
            Ok(m) => Some(m.event.clone()),
            Err(broadcast::error::TryRecvError::Empty) => None,
            Err(_) => {
                g.closed = true;
                None
            }
        }
    }

    pub fn try_iter(&self) -> impl Iterator<Item = Event> + '_ {
        std::iter::from_fn(|| self.next())
    }
}

/// RFC 7396 merge of `patch` into the JSON view of `cur`, deserialized back to `T`.
/// Any failure is a 422-style `body` error, as for a malformed full body.
fn apply_patch<C: Serialize, T: serde::de::DeserializeOwned>(
    cur: &C,
    patch: Value,
) -> Result<T, SettingsError> {
    let bad = |m: String| SettingsError::Invalid(FieldError::new("body", &m));
    if !patch.is_object() {
        return Err(bad("expected a JSON object".into()));
    }
    let mut v = serde_json::to_value(cur).map_err(|e| bad(e.to_string()))?;
    crate::models::merge_patch(&mut v, patch);
    serde_json::from_value(v).map_err(|e| bad(e.to_string()))
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Override {
    content: Content,
    since: Instant,
    until: Instant,
}

struct Live {
    /// Latest sample (served by `/state`); `stats_pub` is the snapshot the last `stats` event carried, updated field by field.
    stats: Stats,
    /// `None` until the first publish and after a telemetry change: the next poll then publishes in full.
    stats_pub: (Option<Stats>, Instant),
    fans: Option<FanStatus>,
    /// What the last `fans` event carried, and when.
    fans_pub: (Option<FanStatus>, Instant),
    power: PowerStatus,
    display: DisplayStatus,
    lib_rev: u64,
    update: UpdateStatus,
    time: TimeStatus,
    /// Last published `Event::Time` and when.
    time_pub: (TimeStatus, Instant),
    lw: Option<LwStatus>,
    lw_live: LwLive,
    network: Option<NetworkStatus>,
}

pub struct AppState {
    /// For the callbacks of background clients.
    me: Weak<AppState>,
    pub settings: SettingsStore,
    pub fans: FanClient,
    pub stats: StatsReader,
    pub library: LibraryStore,
    pub media: MediaStore,
    display: Mutex<Display>,
    preview: Mutex<Frame>,
    /// Bumped on each published frame and on shutdown; wakes preview streams.
    frames: tokio::sync::watch::Sender<u64>,
    bus: broadcast::Sender<Arc<Msg>>,
    live: Mutex<Live>,
    over: Mutex<Option<Override>>,
    /// The setup screen: shown whenever no timed override is up, until cleared.
    screen: Mutex<Option<(Content, Instant)>>,
    /// Serialises setters (update + publish + fan push) so events and pushes stay ordered.
    order: Mutex<()>,
    stop: AtomicBool,
    reinit_s: std::sync::atomic::AtomicU32,
    /// RAM only; nothing here is ever written to disk.
    lw: Mutex<LwRt>,
    time: Mutex<TimePoller>,
    ptp: crate::lw::ptp::PtpShared,
    boot_id: String,
}

/// Random per process, not the kernel's boot id: an app update restarts only the app, and
/// clients must resend what it held in RAM.
fn new_boot_id() -> String {
    let mut b = [0u8; 16];
    let _ = getrandom::fill(&mut b);
    hex::encode(b)
}

pub fn utc_now_s() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

fn zero_power() -> PowerStatus {
    PowerStatus {
        estimate: PowerEstimate {
            panel_a: [0.0; 2],
            strip_a: 0.0,
        },
        scale: 1.0,
    }
}

/// Next `stats` event, or `None` when nothing is due. `published` is the snapshot the last event
/// carried, `latest` the current sample, `since` the time of that event.
///
/// Every field is gated on its own, so an event never drags along jitter that has not crossed
/// its own threshold. Temperature, load, memory and disk take the latest value once it differs
/// from `published` by at least its delta (hysteresis against the published value, not the
/// previous sample); clock moves by 10 MHz, core volts by 0.01 V. Temperature appearing or
/// vanishing, throttle and under-voltage flags and counts copy at once. Uptime is copied only
/// when an event goes out. After `heartbeat_s` an event goes out with the old gated values and the
/// new uptime: a drift below a delta is within tolerance by definition, so the heartbeat does not
/// refresh it. `/state` is unaffected and serves the latest sample.
fn stats_step(
    published: Option<&Stats>,
    latest: &Stats,
    cfg: &StatsReporting,
    since: Duration,
) -> Option<Stats> {
    // Nothing published yet (startup, config change): the first event is the full sample.
    let Some(p) = published else {
        return Some(latest.clone());
    };
    // Slightly under `tol` so f32 rounding (50.00 to 50.01) still counts as a full step.
    let far = |a: f32, b: f32, tol: f32| (a - b).abs() >= tol * 0.999;
    let far_opt = |a: Option<f32>, b: Option<f32>, tol: f32| match (a, b) {
        (Some(a), Some(b)) => far(a, b, tol),
        (a, b) => a.is_some() != b.is_some(),
    };
    // Exhaustive on purpose: a new `Stats` field must be handled here to compile.
    let Stats {
        temp_c,
        clock_mhz,
        core_volts,
        load_1m,
        mem_used_pct,
        disk_used_pct,
        throttled,
        under_voltage_now,
        throttled_now,
        uptime_s,
        undervoltage,
    } = latest;
    let mut moved = false;
    let mut gate = |hit: bool| {
        moved |= hit;
        hit
    };
    let out = Stats {
        temp_c: if gate(far_opt(p.temp_c, *temp_c, cfg.temp_c_delta)) {
            *temp_c
        } else {
            p.temp_c
        },
        clock_mhz: if gate(far(p.clock_mhz, *clock_mhz, 10.0)) {
            *clock_mhz
        } else {
            p.clock_mhz
        },
        core_volts: if gate(far_opt(p.core_volts, *core_volts, 0.01)) {
            *core_volts
        } else {
            p.core_volts
        },
        load_1m: if gate(far(p.load_1m, *load_1m, cfg.load_delta)) {
            *load_1m
        } else {
            p.load_1m
        },
        mem_used_pct: if gate(far(p.mem_used_pct, *mem_used_pct, cfg.mem_pct_delta)) {
            *mem_used_pct
        } else {
            p.mem_used_pct
        },
        disk_used_pct: if gate(far(p.disk_used_pct, *disk_used_pct, cfg.disk_pct_delta)) {
            *disk_used_pct
        } else {
            p.disk_used_pct
        },
        throttled: if gate(p.throttled != *throttled) {
            *throttled
        } else {
            p.throttled
        },
        under_voltage_now: if gate(p.under_voltage_now != *under_voltage_now) {
            *under_voltage_now
        } else {
            p.under_voltage_now
        },
        throttled_now: if gate(p.throttled_now != *throttled_now) {
            *throttled_now
        } else {
            p.throttled_now
        },
        undervoltage: if gate(p.undervoltage != *undervoltage) {
            *undervoltage
        } else {
            p.undervoltage
        },
        // Uptime never gates; it rides along when an event goes out.
        uptime_s: *uptime_s,
    };
    (moved || since >= Duration::from_secs(u64::from(cfg.heartbeat_s))).then_some(out)
}

/// Mode, percent or fault changes publish at once; RPM-only changes at most every `rpm_every`.
fn fans_publish(
    sent: &Option<FanStatus>,
    new: &Option<FanStatus>,
    since: Duration,
    rpm_every: Duration,
) -> bool {
    let (Some(old), Some(new)) = (sent, new) else {
        return sent != new;
    };
    if old == new {
        return false;
    }
    let mut o = old.clone();
    for (a, b) in o.fans.iter_mut().zip(&new.fans) {
        a.rpm = b.rpm;
    }
    o != *new || since >= rpm_every
}

fn power_changed(a: &PowerStatus, b: &PowerStatus) -> bool {
    (a.scale - b.scale).abs() >= 0.01
        || (a.estimate.strip_a - b.estimate.strip_a).abs() >= 0.05
        || a.estimate
            .panel_a
            .iter()
            .zip(&b.estimate.panel_a)
            .any(|(x, y)| (x - y).abs() >= 0.05)
}

impl AppState {
    pub fn new(
        settings: SettingsStore,
        fans: FanClient,
        stats: StatsReader,
        library: LibraryStore,
        media: MediaStore,
    ) -> Arc<AppState> {
        // Gallery rows whose media is gone are dropped on load.
        let mut order = settings.get_arc().living_window.gallery_order.clone();
        if retain_gallery_media(&mut order, |id| media.exists_persistent(id)) {
            if let Err(e) = settings.update(|s| s.living_window.gallery_order = order) {
                eprintln!("gallery order: {e}");
            }
        }
        let rt = LwRt::default();
        rt.data.images.0.set_device_loader(Arc::new(media.reader()));
        let live = Live {
            stats: stats.read(),
            stats_pub: (None, Instant::now()),
            fans: fans.status(),
            fans_pub: (fans.status(), Instant::now()),
            power: zero_power(),
            display: DisplayStatus::idle(),
            lib_rev: library.revision(),
            update: UpdateStatus::default(),
            time: TimeStatus::default(),
            time_pub: (TimeStatus::default(), Instant::now()),
            lw: None,
            lw_live: LwLive::default(),
            network: None,
        };
        Arc::new_cyclic(|me| AppState {
            me: me.clone(),
            settings,
            fans,
            stats,
            library,
            media,
            display: Mutex::new(Display::new()),
            preview: Mutex::new(Frame::blank()),
            frames: tokio::sync::watch::channel(0).0,
            bus: broadcast::channel(QUEUE).0,
            live: Mutex::new(live),
            over: Mutex::new(None),
            screen: Mutex::new(None),
            order: Mutex::new(()),
            stop: AtomicBool::new(false),
            reinit_s: 0.into(),
            lw: Mutex::new(rt),
            time: Mutex::new(TimePoller::new()),
            ptp: Default::default(),
            boot_id: new_boot_id(),
        })
    }

    pub fn snapshot(&self) -> FullState {
        self.snap(&lock(&self.live))
    }

    /// `snap` for a `Full` event: later `stats` events must not go back behind it, so the
    /// published snapshot becomes the latest sample (the heartbeat timer is left alone).
    fn snap_full(&self, l: &mut Live) -> FullState {
        l.stats_pub.0 = Some(l.stats.clone());
        self.snap(l)
    }

    fn snap(&self, l: &Live) -> FullState {
        let s = self.settings.get();
        FullState {
            panel: s.panel,
            strip: s.strip,
            fans: l.fans.clone(),
            stats: l.stats.clone(),
            power: l.power.clone(),
            power_settings: s.power,
            display: l.display.clone(),
            library_revision: l.lib_rev,
            update: UpdateStatus {
                auto: s.update.auto,
                ..l.update.clone()
            },
            boot_id: self.boot_id.clone(),
            network: l.network.clone(),
            lw_live: l.lw_live.clone(),
            time: l.time.clone(),
            lw: l.lw.clone(),
            lw_settings: Some(crate::api::lw_settings_view(&s.living_window)),
        }
    }

    /// Current update status (`auto` always from settings).
    pub fn update_status(&self) -> UpdateStatus {
        self.snapshot().update
    }

    /// Change the update status and publish `Event::Update` if it changed.
    pub fn modify_update(&self, f: impl FnOnce(&mut UpdateStatus)) {
        let mut l = lock(&self.live);
        let before = self.snap(&l).update;
        f(&mut l.update);
        let after = self.snap(&l).update;
        if after != before {
            self.publish(Event::Update(after));
        }
    }

    pub fn set_update_settings(&self, u: UpdateSettings) -> Result<UpdateStatus, SettingsError> {
        let _o = lock(&self.order);
        self.set_update_settings_locked(u)
    }

    /// Merge-patch (RFC 7396) of the stored update settings, under the setter lock.
    pub fn patch_update_settings(&self, patch: Value) -> Result<UpdateStatus, SettingsError> {
        let _o = lock(&self.order);
        let u = apply_patch(&self.settings.get_arc().update, patch)?;
        self.set_update_settings_locked(u)
    }

    fn set_update_settings_locked(&self, u: UpdateSettings) -> Result<UpdateStatus, SettingsError> {
        let before = self.update_status();
        self.settings.update(|s| s.update = u)?;
        let after = self.update_status();
        if after != before {
            self.publish(Event::Update(after.clone()));
        }
        Ok(after)
    }

    /// Yields `Full` first, then changes.
    pub fn subscribe(&self) -> Subscription {
        let (first, rx) = self.subscribe_bus();
        Subscription {
            inner: Mutex::new(SubInner {
                first: Some(first.event.clone()),
                rx,
                closed: false,
            }),
        }
    }

    /// A full-state message and the stream of changes after it. A receiver that falls
    /// more than `QUEUE` events behind gets `Lagged`; call this again to resync.
    pub fn subscribe_bus(&self) -> (Arc<Msg>, broadcast::Receiver<Arc<Msg>>) {
        let mut live = lock(&self.live);
        let rx = self.bus.subscribe();
        (Msg::new(Event::Full(self.snap_full(&mut live))), rx)
    }

    fn publish(&self, e: Event) {
        // Nothing is serialized or allocated while no one listens.
        if self.bus.receiver_count() > 0 {
            let _ = self.bus.send(Msg::new(e));
        }
    }

    pub fn set_panel(&self, p: PanelSettings) -> Result<PanelSettings, SettingsError> {
        let _o = lock(&self.order);
        self.set_panel_locked(p)
    }

    /// `PUT /panel`: absent `brightness_cap`, `output_curve` and `gamma` keep the stored ones.
    pub fn update_panel(&self, u: PanelUpdate) -> Result<PanelSettings, SettingsError> {
        let _o = lock(&self.order);
        let cur = self.settings.get_arc().panel.clone();
        self.set_panel_locked(u.into_settings(&cur))
    }

    /// Merge-patch (RFC 7396) of the stored panel settings, under the setter lock.
    pub fn patch_panel(&self, patch: Value) -> Result<PanelSettings, SettingsError> {
        let _o = lock(&self.order);
        let cur = self.settings.get_arc().panel.clone();
        // A null removes the key, so serde's defaults reset it (cap, curve and gamma included).
        let p: PanelSettings = apply_patch(&cur, patch)?;
        self.set_panel_locked(p)
    }

    fn set_panel_locked(&self, p: PanelSettings) -> Result<PanelSettings, SettingsError> {
        let cur = self.settings.get();
        // The built-in lw-* playlists exist only while Living Window is enabled.
        let lw_pick = cur.living_window.enabled && is_lw_content(&p.content);
        // `order` also guards the library deletes, so a checked id cannot vanish before it is stored.
        if let (false, Content::Page { id } | Content::Playlist { id }) = (lw_pick, &p.content) {
            let lib: Arc<Library> = self.library.get();
            let found = match &p.content {
                Content::Page { .. } => lib.pages.iter().any(|x| x.id == *id),
                _ => lib.playlists.iter().any(|x| x.id == *id),
            };
            if !found {
                return Err(SettingsError::Invalid(FieldError::new(
                    "content.id",
                    "no such page or playlist",
                )));
            }
        }
        let was_lw = is_lw_content(&cur.panel.content);
        let s = self.settings.update(|s| s.panel = p)?;
        {
            let mut rt = lock(&self.lw);
            if !lw_pick {
                rt.saved = None;
            } else if !was_lw {
                rt.saved = Some(cur.panel.content);
            }
        }
        self.publish(Event::Panel(s.panel.clone()));
        Ok(s.panel)
    }

    /// Publish `Event::Library` if the library or media changed since the last one.
    pub fn sync_library_event(&self) {
        let rev = self.library.revision();
        let mut l = lock(&self.live);
        if rev != l.lib_rev {
            l.lib_rev = rev;
            self.publish(Event::Library { revision: rev });
        }
    }

    pub fn put_page(&self, page: Page) -> Result<(), LibError> {
        let _o = lock(&self.order);
        let r = self
            .library
            .put_page(page, &|m| self.media.exists_persistent(m));
        drop(_o);
        self.flush();
        self.sync_library_event();
        r
    }

    /// Fails with `InUse` while a playlist or the panel shows the page.
    pub fn delete_page(&self, id: &str) -> Result<(), LibError> {
        let _o = lock(&self.order);
        let on_panel =
            matches!(self.settings.get_arc().panel.content, Content::Page { id: ref x } if x == id);
        let r = if on_panel && self.library.get().pages.iter().any(|p| p.id == id) {
            let mut users = self.library.get().referrers(Ref::Page(id));
            users.push("panel".into());
            Err(LibError::InUse(users))
        } else {
            self.library.delete_page(id)
        };
        drop(_o);
        self.flush();
        self.sync_library_event();
        r
    }

    pub fn put_playlist(&self, pl: Playlist) -> Result<(), LibError> {
        let _o = lock(&self.order);
        let r = self.library.put_playlist(pl);
        drop(_o);
        self.flush();
        self.sync_library_event();
        r
    }

    /// Fails with `InUse(["panel"])` while the panel shows the playlist.
    pub fn delete_playlist(&self, id: &str) -> Result<(), LibError> {
        let _o = lock(&self.order);
        let on_panel = matches!(self.settings.get_arc().panel.content, Content::Playlist { id: ref x } if x == id);
        let r = if on_panel && self.library.get().playlists.iter().any(|p| p.id == id) {
            Err(LibError::InUse(vec!["panel".into()]))
        } else {
            self.library.delete_playlist(id)
        };
        drop(_o);
        self.flush();
        self.sync_library_event();
        r
    }

    pub fn add_media(
        &self,
        bytes: &[u8],
        name: &str,
        temporary: bool,
    ) -> Result<MediaInfo, MediaError> {
        let r = self.media.add(bytes, name, temporary);
        if r.is_ok() {
            self.library.bump();
            self.sync_library_event();
        }
        r
    }

    /// Fails with `InUse` while a page shows the media.
    pub fn delete_media(&self, id: &str) -> Result<(), MediaDelete> {
        let _o = lock(&self.order);
        let users = self.library.get().referrers(Ref::Media(id));
        if !users.is_empty() {
            return Err(MediaDelete::InUse(users));
        }
        self.media.delete(id).map_err(MediaDelete::Media)?;
        self.drop_gallery_media(id);
        drop(_o);
        self.flush();
        self.library.bump();
        self.sync_library_event();
        Ok(())
    }

    /// Removes a deleted photo from the Gallery order (under the setter lock).
    fn drop_gallery_media(&self, id: &str) {
        let mut order = self.settings.get_arc().living_window.gallery_order.clone();
        if retain_gallery_media(&mut order, |x| x != id) {
            match self
                .settings
                .update(|s| s.living_window.gallery_order = order)
            {
                Ok(s) => {
                    lock(&self.lw).rev += 1;
                    let view = crate::api::lw_settings_view(&s.living_window);
                    self.publish(Event::LwSettings(view));
                }
                Err(e) => eprintln!("gallery order: {e}"),
            }
        }
        lock(&self.lw).data.images.0.forget_device(id);
    }

    pub fn set_strip(&self, p: StripSettings) -> Result<StripSettings, SettingsError> {
        let _o = lock(&self.order);
        self.set_strip_locked(p)
    }

    /// Merge-patch (RFC 7396) of the stored strip settings, under the setter lock.
    pub fn patch_strip(&self, patch: Value) -> Result<StripSettings, SettingsError> {
        let _o = lock(&self.order);
        let p = apply_patch(&self.settings.get_arc().strip, patch)?;
        self.set_strip_locked(p)
    }

    fn set_strip_locked(&self, p: StripSettings) -> Result<StripSettings, SettingsError> {
        if p.effect == StripEffect::Scene && !self.settings.get_arc().living_window.enabled {
            return Err(SettingsError::Invalid(FieldError::new(
                "effect",
                "scene needs Living Window enabled",
            )));
        }
        let s = self.settings.update(|s| s.strip = p)?;
        self.publish(Event::Strip(s.strip.clone()));
        Ok(s.strip)
    }

    /// Merge-patch (RFC 7396) of the stored power settings, under the setter lock.
    pub fn patch_power(&self, patch: Value) -> Result<PowerSettings, SettingsError> {
        let _o = lock(&self.order);
        let p = apply_patch(&self.settings.get_arc().power, patch)?;
        self.set_power_locked(p)
    }

    pub fn set_power(&self, p: PowerSettings) -> Result<PowerSettings, SettingsError> {
        let _o = lock(&self.order);
        self.set_power_locked(p)
    }

    fn set_power_locked(&self, p: PowerSettings) -> Result<PowerSettings, SettingsError> {
        let s = self.settings.update(|s| s.power = p)?;
        self.publish(Event::PowerSettings(s.power.clone()));
        Ok(s.power)
    }

    /// Merge-patch (RFC 7396) of the stored telemetry settings, under the setter lock.
    pub fn patch_telemetry(&self, patch: Value) -> Result<TelemetrySettings, SettingsError> {
        let _o = lock(&self.order);
        let t = apply_patch(&self.settings.get_arc().telemetry, patch)?;
        self.set_telemetry_locked(t)
    }

    /// Merge-patch (RFC 7396) of the network access settings.
    pub fn patch_network(&self, patch: Value) -> Result<NetworkSettings, SettingsError> {
        let _o = lock(&self.order);
        let n: NetworkSettings = apply_patch(&self.settings.get_arc().network, patch)?;
        n.validate().map_err(SettingsError::Invalid)?;
        Ok(self.settings.update(|s| s.network = n)?.network)
    }

    pub fn set_telemetry(&self, t: TelemetrySettings) -> Result<TelemetrySettings, SettingsError> {
        let _o = lock(&self.order);
        self.set_telemetry_locked(t)
    }

    fn set_telemetry_locked(
        &self,
        t: TelemetrySettings,
    ) -> Result<TelemetrySettings, SettingsError> {
        // Validate on its own so a 422 names `stats.heartbeat_s`, not `telemetry.stats.heartbeat_s`.
        t.validate().map_err(SettingsError::Invalid)?;
        let s = self.settings.update(|s| s.telemetry = t)?;
        lock(&self.live).stats_pub.0 = None;
        // A disconnected link is fine: the window is pushed again on reconnect.
        let _ = self.fans.set_window(s.telemetry.fans.rpm_window_s);
        Ok(s.telemetry)
    }

    pub fn set_fan(&self, index: usize, f: FanSettings) -> Result<FanSettings, SettingsError> {
        Self::check_fan(index)?;
        let _o = lock(&self.order);
        self.set_fan_locked(index, f)
    }

    /// Merge-patch (RFC 7396) of one fan's stored settings, under the setter lock.
    pub fn patch_fan(&self, index: usize, patch: Value) -> Result<FanSettings, SettingsError> {
        Self::check_fan(index)?;
        let _o = lock(&self.order);
        let f = apply_patch(&self.settings.get_arc().fans[index], patch)?;
        self.set_fan_locked(index, f)
    }

    fn check_fan(index: usize) -> Result<(), SettingsError> {
        if index > 1 {
            return Err(SettingsError::Invalid(FieldError::new(
                "fan",
                "index must be 0 or 1",
            )));
        }
        Ok(())
    }

    fn set_fan_locked(&self, index: usize, f: FanSettings) -> Result<FanSettings, SettingsError> {
        let s = self.settings.update(|s| s.fans[index] = f)?;
        // A disconnected link is fine: settings are pushed again on reconnect.
        let _ = self.fans.set(s.fans.clone());
        self.refresh_fans();
        Ok(s.fans[index].clone())
    }

    /// Show `content` (panel forced on) for `for_`, without touching stored settings.
    pub fn set_panel_override(&self, content: Content, for_: Duration) {
        *lock(&self.over) = Some(Override {
            content,
            since: Instant::now(),
            until: Instant::now() + for_,
        });
    }

    /// Drop the override at once (e.g. when the pairing code that set it ends).
    pub fn clear_panel_override(&self) {
        *lock(&self.over) = None;
    }

    /// Show `content` whenever no timed override is up, until `None`. Unchanged content
    /// keeps its start, so scrolling text does not jump back.
    pub fn set_setup_screen(&self, content: Option<Content>) {
        let mut s = lock(&self.screen);
        match content {
            Some(c) if s.as_ref().is_some_and(|(o, _)| *o == c) => {}
            c => *s = c.map(|c| (c, Instant::now())),
        }
    }

    /// Keeps the network status and publishes `Event::Network` if it is news.
    pub fn set_network(&self, mut n: NetworkStatus) {
        let mut l = lock(&self.live);
        if let Some(prev) = &l.network {
            steady_signal(prev, &mut n);
            if *prev == n {
                return;
            }
        }
        l.network = Some(n.clone());
        self.publish(Event::Network(n));
    }

    /// The active access point's strength, patched into the kept status without reading
    /// anything; news only from `SIGNAL_STEP` points on.
    pub fn set_wifi_signal(&self, pct: u8) {
        let mut l = lock(&self.live);
        let Some(n) = &mut l.network else { return };
        let Some(c) = n
            .connections
            .iter_mut()
            .find(|c| c.interface == NetInterface::Wifi && c.connected)
        else {
            return;
        };
        if c.signal_pct.is_some_and(|o| o.abs_diff(pct) < SIGNAL_STEP) {
            return;
        }
        c.signal_pct = Some(pct);
        if n.interface == NetInterface::Wifi {
            n.signal_pct = Some(pct);
        }
        let n = n.clone();
        self.publish(Event::Network(n));
    }

    /// Publishes `Event::LwLive` if what it carries changed.
    pub(crate) fn sync_lw_live(&self) {
        // Lock order: `lw`, then `live`.
        let rt = lock(&self.lw);
        let raw = rt.data.raw();
        let now = LwLive {
            lux: raw.ambient.flatten().and_then(|a| a.lux).map(f64::round),
            media: raw.media.flatten().map(|m| LwTrack {
                title: m.title,
                artist: m.artist,
            }),
            mosaic: rt
                .mosaic
                .as_ref()
                .map(Mosaic::status)
                .map(|m| LwMosaicLive {
                    connected: m.connected,
                    state: m.state.into(),
                    last_error: m.last_error,
                }),
        };
        let mut l = lock(&self.live);
        if l.lw_live != now {
            l.lw_live = now.clone();
            self.publish(Event::LwLive(now));
        }
    }

    /// Replace settings, library and persistent media with validated backup content.
    pub(crate) fn restore(
        &self,
        mut settings: crate::models::Settings,
        lib: Library,
        media: Prepared,
    ) -> Result<(), BackupError> {
        let _o = lock(&self.order);
        let prev_lib = (*self.library.get()).clone();
        let prev_set = self.settings.get();
        let ids = media.ids();
        retain_gallery_media(&mut settings.living_window.gallery_order, |id| {
            ids.contains(id)
        });
        let staged = self.media.stage(media)?;
        // Order: media index (old + new), library, settings, final index, old files last.
        if let Err(e) = staged.publish() {
            staged.abort();
            return Err(e.into());
        }
        if let Err(e) = self.library.replace(lib) {
            staged.rollback();
            return Err(e.into());
        }
        let s = match self.settings.update(|s| {
            *s = settings;
            // Backups carry no key: a restore keeps the stored one.
            if s.living_window.mosaic.api_key.is_empty() {
                s.living_window.mosaic.api_key = prev_set.living_window.mosaic.api_key.clone();
            }
        }) {
            Ok(s) => s,
            Err(e) => {
                self.rollback_lib(prev_lib);
                staged.rollback();
                return Err(e.into());
            }
        };
        // Settings must be on disk before the old media files are deleted.
        let flushed = self.settings.flush().map_err(BackupError::from);
        if let Err(e) = flushed.and_then(|()| staged.finish().map_err(Into::into)) {
            self.rollback_lib(prev_lib);
            if let Err(e) = self.settings.update(|s| *s = prev_set) {
                eprintln!("restore: cannot roll back settings: {e}");
            }
            staged.rollback();
            return Err(e);
        }
        if !s.living_window.enabled {
            self.lw_images_off();
        }
        lock(&self.lw).data.images.0.forget_devices();
        self.lw_sync();
        let _ = self.fans.set(s.fans.clone());
        let _ = self.fans.set_window(s.telemetry.fans.rpm_window_s);
        self.refresh_fans();
        let mut l = lock(&self.live);
        l.lib_rev = self.library.revision();
        let full = Event::Full(self.snap_full(&mut l));
        self.publish(full);
        Ok(())
    }

    fn rollback_lib(&self, prev: Library) {
        if let Err(e) = self.library.replace(prev) {
            eprintln!("restore: cannot roll back library: {e}");
        }
    }

    /// Settings, library and persistent media as of one moment.
    pub(crate) fn backup_snapshot(
        &self,
    ) -> (
        crate::models::Settings,
        Library,
        Vec<(MediaInfo, std::fs::File)>,
    ) {
        let _o = lock(&self.order);
        let mut settings = self.settings.get();
        // The Mosaic key is a secret: it never leaves the unit.
        settings.living_window.mosaic.api_key.clear();
        (
            settings,
            (*self.library.get()).clone(),
            self.media.snapshot_files(),
        )
    }

    pub fn notify(&self, n: Notification) -> Result<u64, NotifyError> {
        n.validate().map_err(NotifyError::Invalid)?;
        for (field, id) in [("icon", &n.icon), ("image", &n.image)] {
            if id.as_deref().is_some_and(|m| !self.media.exists(m)) {
                return Err(NotifyError::Invalid(FieldError::new(
                    field,
                    "unknown media",
                )));
            }
        }
        Ok(lock(&self.display).notify(n)?)
    }

    pub fn dismiss(&self, id: u64) -> bool {
        lock(&self.display).dismiss(id)
    }

    pub fn clear_notifications(&self) {
        lock(&self.display).clear();
    }

    pub fn notifications(&self) -> Vec<NotificationInfo> {
        lock(&self.display).queue()
    }

    /// The last frame the engine published (about 10 per second).
    pub fn preview_frame(&self) -> Frame {
        lock(&self.preview).clone()
    }

    /// Ticks after every published frame and on shutdown; for `GET /preview/stream`.
    pub fn frame_ticks(&self) -> tokio::sync::watch::Receiver<u64> {
        self.frames.subscribe()
    }

    /// True once `shutdown()` ran.
    pub fn is_stopped(&self) -> bool {
        self.stop.load(Relaxed)
    }

    /// Publishes the status with the pause state read under the display lock, which is kept
    /// while `live` is taken (display -> live, the usual order). A pause change that lands in
    /// between (`apply_hold`) therefore waits, so a stale `paused_until` is never published
    /// after a newer one. Both locks are already taken every frame; none is new.
    fn set_display_status(&self, mut st: DisplayStatus) {
        let mut d = lock(&self.display);
        let now = Instant::now();
        d.hold_tick(now);
        (st.paused, st.paused_until) = d.held(now, utc_now_s());
        let mut l = lock(&self.live);
        // The countdown alone is not an event; GET /state and the next change carry the fresh value.
        let mut same = l.display.clone();
        same.item_remaining_ms = st.item_remaining_ms;
        // A rise means the item restarted (a single-item playlist repeats, or the same item was
        // re-selected), which clients would otherwise never learn of.
        // Jitter in the countdown must not count: require a real jump.
        let restarted = match (st.item_remaining_ms, l.display.item_remaining_ms) {
            (Some(new), Some(old)) => new > old.saturating_add(500),
            _ => false,
        };
        if same != st || restarted {
            l.display = st.clone();
            self.publish(Event::Display(st));
        } else {
            l.display.item_remaining_ms = st.item_remaining_ms;
        }
    }

    fn refresh_fans(&self) {
        let mut l = lock(&self.live);
        let now = self.fans.status();
        l.fans = now.clone();
        let every = Duration::from_secs(u64::from(
            self.settings.get_arc().telemetry.fans.rpm_window_s,
        ));
        if fans_publish(&l.fans_pub.0, &now, l.fans_pub.1.elapsed(), every) {
            l.fans_pub = (now.clone(), Instant::now());
            self.publish(Event::Fans(now));
        }
    }

    /// Raw LW data and its revision.
    pub fn lw_data(&self) -> (Arc<LwData>, u64) {
        let rt = lock(&self.lw);
        (rt.data.clone(), rt.rev)
    }

    /// Apply a snapshot (`replace` = PUT: absent blocks are cleared; else PATCH). Returns the revision.
    pub fn lw_push(&self, snap: &LwSnapshot, replace: bool) -> Result<u64, FieldError> {
        snap.validate()?;
        let mut rt = lock(&self.lw);
        Arc::make_mut(&mut rt.data).apply(snap, Instant::now(), replace);
        rt.rev += 1;
        let rev = rt.rev;
        drop(rt);
        self.sync_lw_live();
        Ok(rev)
    }

    /// Queue an image for `slot` (RAM only); returns the revision it will have.
    pub fn lw_put_image(&self, slot: Slot, bytes: Vec<u8>) -> Result<u64, LwCtlError> {
        if !self.settings.get_arc().living_window.enabled {
            return Err(LwCtlError::Disabled);
        }
        let mut rt = lock(&self.lw);
        // Disabling clears the worker under this lock; look again so it is not restarted.
        if !self.settings.get_arc().living_window.enabled {
            return Err(LwCtlError::Disabled);
        }
        let store = rt.data.images.0.clone();
        let pipe = rt.pipe.get_or_insert_with(|| Pipeline::start(store));
        Ok(pipe.submit(slot, bytes))
    }

    /// Stops the image worker and drops every image (Living Window disabled).
    fn lw_images_off(&self) {
        let mut rt = lock(&self.lw);
        rt.mosaic = None;
        rt.pipe = None;
        rt.data.images.0.clear();
    }

    /// `PUT /lw/settings`. Disabling restores the content saved before an `lw-*` playlist was
    /// picked (else Blank) and turns a `scene` strip effect into `solid`.
    pub fn set_lw_settings(&self, new: LwSettings) -> Result<LwSettings, SettingsError> {
        let _o = lock(&self.order);
        self.set_lw_settings_locked(new)
    }

    /// `PUT /lw/settings` as a merge-patch (RFC 7396) of the stored settings, under the setter
    /// lock. The Mosaic key is never part of the merge base, so it is kept unless the patch
    /// sets `api_key` or `clear_api_key`.
    pub fn patch_lw_settings(&self, patch: Value) -> Result<LwSettings, SettingsError> {
        let _o = lock(&self.order);
        let mut cur = self.settings.get_arc().living_window.clone();
        cur.mosaic = cur.mosaic.redacted();
        if let Some(arr) = patch.get("home_loop").filter(|v| v.is_array()) {
            if let Ok(list) = serde_json::from_value::<Vec<crate::models::LwHomeScene>>(arr.clone())
            {
                crate::models::check_home_loop_input(&list).map_err(SettingsError::Invalid)?;
            }
        }
        if let Some(arr) = patch.get("gallery_order").filter(|v| v.is_array()) {
            if let Ok(list) = serde_json::from_value::<Vec<LwGalleryRow>>(arr.clone()) {
                check_gallery_order_input(&list, |id| self.media.exists_persistent(id))
                    .map_err(SettingsError::Invalid)?;
            }
        }
        let new = apply_patch(&cur, patch)?;
        self.set_lw_settings_locked(new)
    }

    fn set_lw_settings_locked(&self, mut new: LwSettings) -> Result<LwSettings, SettingsError> {
        let before = self.settings.get();
        new.mosaic = new.mosaic.merged(&before.living_window.mosaic);
        // Validate first: a preset must not mask an invalid covered field.
        new.validate().map_err(SettingsError::Invalid)?;
        new.gallery.choose_look(&before.living_window.gallery);
        let mut saved = lock(&self.lw).saved.clone();
        let falling = before.living_window.enabled && !new.enabled;
        let s = self.settings.update(|s| {
            s.living_window = new;
            if falling {
                if is_lw_content(&s.panel.content) {
                    s.panel.content = saved.take().unwrap_or(Content::Blank);
                }
                if s.strip.effect == StripEffect::Scene {
                    s.strip.effect = StripEffect::Solid;
                }
            }
        })?;
        {
            let mut rt = lock(&self.lw);
            rt.rev += 1;
            if falling {
                rt.saved = None;
                rt.control = None;
                rt.mosaic = None;
                rt.pipe = None;
                rt.data.images.0.clear();
                if rt.ovr.as_ref().is_some_and(|o| o.card.is_none()) {
                    rt.ovr = None;
                }
            }
        }
        self.lw_sync();
        if s.living_window.time != before.living_window.time {
            crate::lw::chrony::apply(&s.living_window.time);
        }
        if before.living_window.time.dhcp_backups && !s.living_window.time.dhcp_backups {
            crate::lw::chrony::dhcp_backups_off();
        }
        if s.panel != before.panel {
            self.publish(Event::Panel(s.panel.clone()));
        }
        if s.strip != before.strip {
            self.publish(Event::Strip(s.strip.clone()));
        }
        let view = crate::api::lw_settings_view(&s.living_window);
        if view != crate::api::lw_settings_view(&before.living_window) {
            self.publish(Event::LwSettings(view));
        }
        Ok(s.living_window)
    }

    /// Starts, restarts or stops the Mosaic client and applies the gallery treatment to match the
    /// settings. Nothing runs while Living Window is disabled or Mosaic is not fully configured.
    pub fn lw_sync(&self) {
        let lw = self.settings.get_arc().living_window.clone();
        let want = lw
            .enabled
            .then(|| MosaicCfg::from_settings(&lw.mosaic, &lw.images.allowed_hosts))
            .flatten();
        let mut rt = lock(&self.lw);
        if rt.mosaic.as_ref().map(Mosaic::cfg) != want.as_ref() {
            rt.mosaic = None;
            if let Some(c) = want {
                rt.mosaic = Some(Mosaic::spawn(
                    c,
                    rt.data.images.0.clone(),
                    MosaicOpts {
                        on_status: Some({
                            let me = self.me.clone();
                            Arc::new(move || {
                                if let Some(s) = me.upgrade() {
                                    s.sync_lw_live();
                                }
                            })
                        }),
                        ..MosaicOpts::default()
                    },
                ));
            }
        }
        let store = rt.data.images.0.clone();
        // Device photos are prepared by the image worker.
        if lw.enabled && lw.gallery_order.iter().any(|r| r.id.is_some()) {
            rt.pipe
                .get_or_insert_with(|| Pipeline::start(store.clone()));
        }
        drop(rt);
        self.sync_lw_live();
        if lw.enabled && store.set_gallery_opts(lw.gallery) {
            // Re-quantise the held photo off the caller's thread.
            let _ = std::thread::Builder::new()
                .name("lw-retreat".into())
                .spawn(move || {
                    crate::lw::image::nice_thread();
                    store.retreat_gallery();
                });
        }
    }

    /// Mosaic client status; `None` while no client runs.
    pub fn lw_mosaic_status(&self) -> Option<MosaicStatus> {
        lock(&self.lw).mosaic.as_ref().map(Mosaic::status)
    }

    /// `POST /display/step`: move to the next or previous page, scene or world.
    pub fn display_step(&self, dir: StepDir, target: StepTarget) -> Result<StepAck, StepError> {
        let cfg = self.settings.get_arc();
        let enabled = cfg.living_window.enabled;
        let (source, playlist, lw) = {
            let l = lock(&self.live);
            (l.display.source, l.display.playlist.clone(), l.lw.clone())
        };
        if source == Source::Override {
            return Err(StepError);
        }
        let on_lw = enabled
            && source == Source::Playlist
            && playlist.as_deref().is_some_and(|p| p.starts_with("lw-"));
        let lwc = |next, prev| {
            let req = if dir == StepDir::Next { next } else { prev };
            self.lw_control(req).map_err(|_| StepError)
        };
        // As last published; before the first frame nothing is known and the step is accepted.
        let weather = lw.as_ref().is_some_and(|s| s.scene == "weather");
        let lone_scene = lw.as_ref().is_some_and(|s| s.loop_len == Some(1));
        // A takeover hides the loop: a step would move what nobody sees.
        let alert = lw.as_ref().is_some_and(|s| s.scene == "alert");
        let world = || -> Result<StepAck, StepError> {
            if alert {
                return Err(StepError);
            }
            lwc(LwControlReq::NextWorld, LwControlReq::PrevWorld)?;
            Ok(StepAck {
                target: "world".into(),
                playlist: playlist.clone(),
                ..StepAck::default()
            })
        };
        let scene = || -> Result<StepAck, StepError> {
            if lone_scene || alert {
                return Err(StepError);
            }
            lwc(LwControlReq::NextScene, LwControlReq::PrevScene)?;
            Ok(StepAck {
                target: "scene".into(),
                playlist: playlist.clone(),
                ..StepAck::default()
            })
        };
        match target {
            StepTarget::Scene if on_lw => scene(),
            StepTarget::World if on_lw => world(),
            StepTarget::Scene | StepTarget::World => Err(StepError),
            StepTarget::Page | StepTarget::Auto => {
                if target == StepTarget::Page && source == Source::Notification {
                    return Err(StepError);
                }
                let lib = self.library.get();
                let r = lock(&self.display).step(
                    Instant::now(),
                    dir,
                    &cfg.panel.content,
                    &lib,
                    enabled,
                );
                match r {
                    StepResult::Notification { id } => Ok(StepAck {
                        target: "notification".into(),
                        notification: Some(id),
                        ..StepAck::default()
                    }),
                    StepResult::Page { idx, count, page } => {
                        let mut l = lock(&self.live);
                        l.display.page = Some(page.clone());
                        l.display.page_index = Some(idx);
                        l.display.page_count = Some(count);
                        self.publish(Event::Display(l.display.clone()));
                        Ok(StepAck {
                            target: "page".into(),
                            playlist: l.display.playlist.clone(),
                            page: Some(page),
                            page_index: Some(idx),
                            page_count: Some(count),
                            ..StepAck::default()
                        })
                    }
                    StepResult::Lw if target == StepTarget::Auto && weather => world(),
                    StepResult::Lw if target == StepTarget::Auto => scene(),
                    _ => Err(StepError),
                }
            }
        }
    }

    /// `POST /display/pause`: hold the playlist and the Living Window, or let them go on.
    /// `minutes` (1-1440) ends a pause by itself; ignored when `on` is false.
    pub fn display_pause(
        &self,
        on: bool,
        minutes: Option<u32>,
    ) -> Result<DisplayStatus, FieldError> {
        if minutes.is_some_and(|m| !(1..=1440).contains(&m)) {
            return Err(FieldError::new("minutes", "must be 1-1440"));
        }
        Ok(self.apply_hold(|d, now| d.set_hold(now, on, minutes.filter(|_| on))))
    }

    /// `POST /display/pause` with `delta_minutes`: moves the end of a timed pause; a no-op
    /// unless one runs. The result stays within 1-1440 minutes.
    pub fn display_adjust_pause(&self, delta: i32) -> Result<DisplayStatus, FieldError> {
        if !(-1440..=1440).contains(&delta) {
            return Err(FieldError::new("delta_minutes", "must be -1440 to 1440"));
        }
        Ok(self.apply_hold(|d, now| {
            d.adjust_hold(now, delta);
        }))
    }

    fn apply_hold(&self, f: impl FnOnce(&mut Display, Instant)) -> DisplayStatus {
        let _o = lock(&self.order);
        let held = {
            let mut d = lock(&self.display);
            let now = Instant::now();
            f(&mut d, now);
            d.held(now, utc_now_s())
        };
        let mut l = lock(&self.live);
        if (l.display.paused, l.display.paused_until) != held {
            l.display.paused = held.0;
            l.display.paused_until = held.1;
            self.publish(Event::Display(l.display.clone()));
        }
        l.display.clone()
    }

    /// `POST /lw/control`.
    pub fn lw_control(&self, req: LwControlReq) -> Result<LwControlAck, LwCtlError> {
        let enabled = self.settings.get_arc().living_window.enabled;
        if let LwControlReq::PauseEvents { on, minutes } = &req {
            // Old alias of `POST /display/pause`.
            if !enabled {
                return Err(LwCtlError::Disabled);
            }
            self.display_pause(*on, *minutes)
                .map_err(LwCtlError::Invalid)?;
            return Ok(LwControlAck {
                seq: lock(&self.lw).seq,
            });
        }
        let hold = |h: Option<u32>, d: u32| -> Result<u32, LwCtlError> {
            let h = h.unwrap_or(d);
            if (1..=3600).contains(&h) {
                Ok(h)
            } else {
                Err(LwCtlError::Invalid(FieldError::new(
                    "hold_s",
                    "must be 1-3600",
                )))
            }
        };
        let unknown = |f: &str, m: &str| LwCtlError::Invalid(FieldError::new(f, m));
        let now = Instant::now();
        let mut rt = lock(&self.lw);
        let (ctl, ovr) = match req {
            LwControlReq::TestCard { id, hold_s } => {
                if !LW_CARDS.contains(&id.as_str()) {
                    return Err(unknown("id", "unknown test card"));
                }
                let h = hold(hold_s, 60)?;
                (
                    None,
                    Some(Some(LwOvr {
                        since: now,
                        until: now + Duration::from_secs(h.into()),
                        card: Some(id),
                    })),
                )
            }
            _ if !enabled && req != LwControlReq::Release => return Err(LwCtlError::Disabled),
            LwControlReq::NextScene => (Some(LwControl::NextScene), None),
            LwControlReq::PrevScene => (Some(LwControl::PrevScene), None),
            LwControlReq::NextWorld => (Some(LwControl::NextWorld), None),
            LwControlReq::PrevWorld => (Some(LwControl::PrevWorld), None),
            LwControlReq::TriggerEvent { id } => {
                if let Some(id) = &id {
                    if !crate::lw::world::event_ids().contains(&id.as_str()) {
                        return Err(unknown("id", "unknown event"));
                    }
                }
                (
                    Some(LwControl::TriggerEvent {
                        id: id.unwrap_or_default(),
                    }),
                    None,
                )
            }
            // Handled above as an alias of the display pause.
            LwControlReq::PauseEvents { .. } => return Err(LwCtlError::Disabled),
            LwControlReq::Show {
                scene,
                hold_s,
                world,
                sky,
                tod,
            } => {
                if !LW_SCENES.contains(&scene.as_str()) {
                    return Err(unknown("scene", "unknown scene"));
                }
                if world
                    .as_deref()
                    .is_some_and(|w| !crate::lw::world::WORLD_IDS.contains(&w))
                {
                    return Err(unknown("world", "unknown world"));
                }
                for (f, set) in [("sky", sky.is_some()), ("tod", tod.is_some())] {
                    if set && scene != "weather" {
                        return Err(unknown(f, "only for the weather scene"));
                    }
                }
                let h = hold(hold_s, 20)?;
                (
                    Some(LwControl::Show {
                        scene,
                        hold_s: h,
                        world,
                        sky: sky.map(Sky::from),
                        tod: tod.map(Tod::from),
                    }),
                    Some(Some(LwOvr {
                        since: now,
                        until: now + Duration::from_secs(h.into()),
                        card: None,
                    })),
                )
            }
            LwControlReq::Release => (Some(LwControl::Release), Some(None)),
        };
        if let Some(o) = ovr {
            rt.ovr = o;
        }
        rt.seq += 1;
        rt.rev += 1;
        let seq = rt.seq;
        if let Some(c) = ctl {
            rt.control = Some((seq, c));
        }
        Ok(LwControlAck { seq })
    }

    /// The Director inputs for this frame; cached until something changes.
    fn lw_inputs(
        &self,
        rt: &mut LwRt,
        srev: u64,
        settings: &LwSettings,
        held: (bool, Option<i64>),
    ) -> Arc<LwInputs> {
        let live = lock(&self.live);
        if let Some(c) = &rt.cached {
            // Revisions stand in for a deep compare of the settings.
            if c.rev == rt.rev
                && rt.cached_srev == srev
                && c.time == live.time
                && c.control == rt.control
                && (c.paused, c.paused_until) == held
            {
                return c.clone();
            }
        }
        let i = Arc::new(LwInputs {
            settings: settings.clone(),
            data: rt.data.clone(),
            rev: rt.rev,
            time: live.time.clone(),
            control: rt.control.clone(),
            paused: held.0,
            paused_until: held.1,
            show_until: rt
                .ovr
                .as_ref()
                .filter(|o| o.card.is_none())
                .map(|o| o.until),
        });
        rt.cached = Some(i.clone());
        rt.cached_srev = srev;
        i
    }

    fn poll(&self, last_epoch: &mut u64) {
        let epoch = self.fans.connected_epoch();
        if epoch != *last_epoch {
            *last_epoch = epoch;
            let _o = lock(&self.order);
            let s = self.settings.get_arc();
            let _ = self.fans.set(s.fans.clone());
            let _ = self.fans.set_window(s.telemetry.fans.rpm_window_s);
        }
        self.refresh_fans();
        let now = self.stats.read();
        let cfg = self.settings.get_arc();
        let tcfg = cfg.living_window.time.clone();
        let ptp = lock(&self.ptp).clone();
        let time = lock(&self.time).poll(Instant::now(), &tcfg, &ptp).clone();
        let mut l = lock(&self.live);
        l.time = time;
        if time_due(&l.time_pub, &l.time, Instant::now()) {
            l.time_pub = (l.time.clone(), Instant::now());
            self.publish(Event::Time(l.time.clone()));
        }
        let rev = self.library.revision();
        if rev != l.lib_rev {
            l.lib_rev = rev;
            self.publish(Event::Library { revision: rev });
        }
        l.stats = now.clone();
        if let Some(out) = stats_step(
            l.stats_pub.0.as_ref(),
            &now,
            &cfg.telemetry.stats,
            l.stats_pub.1.elapsed(),
        ) {
            l.stats_pub = (Some(out.clone()), Instant::now());
            self.publish(Event::Stats(out));
        }
    }

    /// PTP status written by the `lw::ptp` driver, read by the time poller.
    pub fn ptp_shared(&self) -> crate::lw::ptp::PtpShared {
        self.ptp.clone()
    }

    /// Seconds between panel config re-sends (0 = never).
    pub fn set_reinit_interval(&self, secs: u32) {
        self.reinit_s.store(secs, Relaxed);
    }

    /// Spawn threads polling stats and fans every `period`; they stop on `shutdown()` or last drop.
    pub fn start_pollers(self: &Arc<Self>, period: Duration) {
        let weak: Weak<AppState> = Arc::downgrade(self);
        crate::pages::refresh_timezone();
        crate::lw::chrony::apply(&self.settings.get_arc().living_window.time);
        self.settings.install_panic_flush();
        self.lw_sync();
        spawn(move || {
            let mut epoch = 0;
            let mut tz = Instant::now();
            loop {
                {
                    let Some(s) = weak.upgrade() else { return };
                    if s.stop.load(Relaxed) {
                        return;
                    }
                    s.poll(&mut epoch);
                    if tz.elapsed() >= Duration::from_secs(60) {
                        tz = Instant::now();
                        crate::pages::refresh_timezone();
                    }
                }
                let end = Instant::now() + period;
                while Instant::now() < end {
                    match weak.upgrade() {
                        Some(s) if !s.stop.load(Relaxed) => {}
                        _ => return,
                    }
                    sleep(Duration::from_millis(10).min(period));
                }
            }
        });
    }

    pub fn shutdown(&self) {
        self.stop.store(true, Relaxed);
        self.frames.send_modify(|n| *n += 1);
        self.flush();
    }

    /// Write pending settings to disk now. Call before reboot, shutdown and update restarts.
    pub fn flush(&self) {
        if let Err(e) = self.settings.flush() {
            eprintln!("settings: flush failed: {e}");
        }
    }
}

impl EngineInputs for AppState {
    fn frame_inputs(&self) -> FrameInputs {
        let (s, srev) = self.settings.snapshot();
        let mut panel = s.panel.clone();
        let over = {
            let mut o = lock(&self.over);
            match o.as_ref() {
                Some(x) if Instant::now() < x.until => Some((x.content.clone(), x.since)),
                Some(_) => {
                    *o = None;
                    None
                }
                None => None,
            }
        };
        let over = over.or_else(|| lock(&self.screen).clone());
        // A test card or `show` held by the LW slot (expired ones are dropped here).
        let lw_ovr = {
            let mut rt = lock(&self.lw);
            if rt.ovr.as_ref().is_some_and(|o| Instant::now() >= o.until) {
                rt.ovr = None;
            }
            rt.ovr.as_ref().map(|o| {
                let mode = match &o.card {
                    Some(id) => LwMode::TestCard {
                        id: id.clone(),
                        until: o.until,
                    },
                    None => LwMode::Playlist(LwPlaylist::Auto),
                };
                (mode, o.since, o.card.is_some())
            })
        };
        let card = lw_ovr.as_ref().is_some_and(|o| o.2);
        let held = {
            let mut d = lock(&self.display);
            let now = Instant::now();
            d.hold_tick(now);
            d.held(now, utc_now_s())
        };
        // While an override is up, notifications are not resolved: a showing one keeps its wall-clock timer.
        let (shown, t0, status) = if let Some((c, since)) = over {
            panel.on = true;
            let st = DisplayStatus {
                source: Source::Override,
                queued: lock(&self.display).pending(),
                ..DisplayStatus::idle()
            };
            (Drawable::Content(c), since, st)
        } else if let Some((mode, since, _)) = lw_ovr {
            panel.on = true;
            let st = DisplayStatus {
                source: Source::Override,
                queued: lock(&self.display).pending(),
                ..DisplayStatus::idle()
            };
            (Drawable::Lw(mode), since, st)
        } else {
            let lib = self.library.get();
            let (d, t0, st) = lock(&self.display).resolve(
                Instant::now(),
                &panel.content,
                &lib,
                s.living_window.enabled,
            );
            (d, t0, st)
        };
        let status = DisplayStatus {
            paused: held.0,
            paused_until: held.1,
            ..status
        };
        self.set_display_status(status);
        let lw = (s.living_window.enabled || card)
            .then(|| self.lw_inputs(&mut lock(&self.lw), srev, &s.living_window, held));
        if lw.is_none() {
            let mut l = lock(&self.live);
            if l.lw.take().is_some() {
                self.publish(Event::Lw(None));
            }
        }
        FrameInputs {
            panel,
            shown,
            t0,
            strip: s.strip.clone(),
            power: s.power.clone(),
            lw,
        }
    }

    fn reinit_interval(&self) -> Option<Duration> {
        if !self.settings.panel_reinit() {
            return None;
        }
        match self.reinit_s.load(Relaxed) {
            0 => None,
            s => Some(Duration::from_secs(s.into())),
        }
    }

    fn take_reinit(&self) -> bool {
        self.stats.take_reinit()
    }

    fn publish_frame(&self, f: &Frame) {
        lock(&self.preview).px.clone_from(&f.px);
        self.frames.send_modify(|n| *n += 1);
    }

    fn publish_lw(&self, st: &LwStatus) {
        let mut l = lock(&self.live);
        let before = l.lw.as_ref().and_then(|s| s.est_ftp_w);
        let key = |s: &LwStatus| {
            (
                s.scene.clone(),
                s.world.clone(),
                s.playlist.clone(),
                s.loop_index,
                s.loop_len,
                s.events_paused_until,
            )
        };
        let moved = key(st) != l.lw.as_ref().map(key).unwrap_or_default();
        l.lw = Some(st.clone());
        if moved {
            self.publish(Event::Lw(Some(st.clone())));
        }
        if st.est_ftp_w != before {
            self.publish(Event::LwRide {
                est_ftp_w: st.est_ftp_w,
            });
        }
    }

    fn media(&self) -> &dyn MediaSource {
        &self.media
    }

    fn publish_power(&self, p: PowerStatus) {
        let mut l = lock(&self.live);
        if power_changed(&l.power, &p) {
            l.power = p.clone();
            self.publish(Event::Power(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_id_is_new_on_every_start() {
        assert_ne!(new_boot_id(), new_boot_id());
    }

    use crate::display::Source;
    use crate::library::{Page, PageKind};
    use crate::models::Rgb;
    use std::fs;
    use std::path::Path;

    fn fan_status(rpm: u32, pct: u8, fault: bool) -> Option<FanStatus> {
        let r = crate::fanlink::FanReading {
            mode: crate::models::FanMode::Auto,
            percent: pct,
            rpm,
            fault,
        };
        Some(FanStatus {
            fans: [r.clone(), r],
        })
    }

    const TEN: Duration = Duration::from_secs(10);

    #[test]
    fn fans_rpm_jitter_publishes_once_per_window() {
        let sent = fan_status(1500, 50, false);
        let s = Duration::from_secs;
        // Jitter inside the window: nothing.
        for (rpm, t) in [(1530, 1), (1470, 4), (1560, 9)] {
            assert!(!fans_publish(&sent, &fan_status(rpm, 50, false), s(t), TEN));
        }
        // After the window, a changed rpm publishes once; an unchanged one never does.
        assert!(fans_publish(
            &sent,
            &fan_status(1560, 50, false),
            s(10),
            TEN
        ));
        assert!(!fans_publish(
            &sent,
            &fan_status(1500, 50, false),
            s(60),
            TEN
        ));
        // A shorter configured window publishes sooner.
        assert!(fans_publish(
            &sent,
            &fan_status(1560, 50, false),
            s(3),
            s(2)
        ));
    }

    #[test]
    fn fans_percent_fault_and_link_publish_at_once() {
        let sent = fan_status(1500, 50, false);
        let z = Duration::ZERO;
        assert!(fans_publish(&sent, &fan_status(1500, 60, false), z, TEN));
        assert!(fans_publish(&sent, &fan_status(0, 50, true), z, TEN));
        assert!(fans_publish(&sent, &None, z, TEN));
        assert!(fans_publish(&None, &sent, z, TEN));
    }

    fn base_stats() -> Stats {
        let mut a =
            crate::stats::StatsReader::new("/nonexistent".into(), "/nonexistent".into()).read();
        a.temp_c = Some(50.0);
        a.core_volts = Some(0.9);
        a
    }

    /// Next event for `a` published and `f` applied to the latest sample, `None` when none is due.
    fn step(
        a: &Stats,
        f: &dyn Fn(&mut Stats),
        cfg: &StatsReporting,
        since: Duration,
    ) -> Option<Stats> {
        let mut b = a.clone();
        f(&mut b);
        stats_step(Some(a), &b, cfg, since)
    }

    #[test]
    fn stats_hysteresis_per_field_against_published_value() {
        let cfg = StatsReporting::default();
        let z = Duration::ZERO;
        let a = base_stats();
        let changed = |f: &dyn Fn(&mut Stats)| step(&a, f, &cfg, z).is_some();
        assert!(!changed(&|s| s.temp_c = Some(50.9)));
        assert!(changed(&|s| s.temp_c = Some(51.0)));
        assert!(changed(&|s| s.temp_c = None));
        assert!(!changed(&|s| s.load_1m = a.load_1m + 0.2));
        assert!(changed(&|s| s.load_1m = a.load_1m + 0.25));
        assert!(!changed(&|s| s.mem_used_pct = a.mem_used_pct + 0.4));
        assert!(changed(&|s| s.mem_used_pct = a.mem_used_pct + 0.5));
        assert!(!changed(&|s| s.disk_used_pct = a.disk_used_pct + 0.005));
        assert!(changed(&|s| s.disk_used_pct = a.disk_used_pct + 0.01));
        assert!(!changed(&|s| s.clock_mhz = a.clock_mhz + 5.0));
        assert!(changed(&|s| s.clock_mhz = a.clock_mhz + 10.0));
        assert!(changed(&|s| s.core_volts = Some(0.92)));
        assert!(changed(&|s| s.throttled_now = !a.throttled_now));
        assert!(changed(&|s| s.under_voltage_now = !a.under_voltage_now));
        assert!(changed(&|s| s.throttled = Some(5)));
        // Uptime alone never publishes.
        assert!(!changed(&|s| s.uptime_s += 100_000));
    }

    #[test]
    fn stats_flap_stays_quiet_but_drift_publishes() {
        // Compared with the last published value: flapping 0.49 either side never fires,
        // a slow drift does once it adds up to the delta.
        let cfg = StatsReporting::default();
        let a = base_stats();
        let t = |c: f32| move |s: &mut Stats| s.temp_c = Some(c);
        for c in [50.49, 50.0, 50.49, 50.0] {
            assert!(step(&a, &t(c), &cfg, Duration::ZERO).is_none());
        }
        assert!(step(&a, &t(50.98), &cfg, Duration::ZERO).is_none());
        assert!(step(&a, &t(51.0), &cfg, Duration::ZERO).is_some());
    }

    #[test]
    fn stats_delta_and_heartbeat_follow_config() {
        let a = base_stats();
        let set = |s: &mut Stats| s.temp_c = Some(50.3);
        let mut cfg = StatsReporting::default();
        assert!(step(&a, &set, &cfg, Duration::ZERO).is_none());
        cfg.temp_c_delta = 0.2;
        assert!(step(&a, &set, &cfg, Duration::ZERO).is_some());
        // Heartbeat: nothing moved, still publishes once it is due.
        let cfg = StatsReporting {
            heartbeat_s: 60,
            ..Default::default()
        };
        let s = Duration::from_secs;
        assert!(step(&a, &|_| {}, &cfg, s(59)).is_none());
        assert!(step(&a, &|_| {}, &cfg, s(60)).is_some());
    }

    #[test]
    fn disk_step_counts_at_nonzero_base() {
        let cfg = StatsReporting::default();
        let mut a = base_stats();
        a.disk_used_pct = 50.0;
        let z = Duration::ZERO;
        assert!(step(&a, &|s| s.disk_used_pct = 50.01, &cfg, z).is_some());
        assert!(step(&a, &|s| s.disk_used_pct = 50.005, &cfg, z).is_none());
    }

    #[test]
    fn stats_event_carries_only_fields_past_their_own_delta() {
        let cfg = StatsReporting::default();
        let a = base_stats();
        let z = Duration::ZERO;
        // Load crosses; temp and mem jitter below their deltas stay at the published values.
        let out = step(
            &a,
            &|s| {
                s.load_1m = a.load_1m + 0.3;
                s.temp_c = Some(50.9);
                s.mem_used_pct = a.mem_used_pct + 0.4;
                s.uptime_s = a.uptime_s + 7;
            },
            &cfg,
            z,
        )
        .unwrap();
        assert_eq!(out.load_1m, a.load_1m + 0.3);
        assert_eq!(out.temp_c, a.temp_c);
        assert_eq!(out.mem_used_pct, a.mem_used_pct);
        assert_eq!(out.uptime_s, a.uptime_s + 7);
        // Temp crosses its own delta; load below its delta stays published.
        let out = step(
            &a,
            &|s| {
                s.temp_c = Some(51.5);
                s.load_1m = a.load_1m + 0.1;
            },
            &cfg,
            z,
        )
        .unwrap();
        assert_eq!((out.temp_c, out.load_1m), (Some(51.5), a.load_1m));
    }

    #[test]
    fn stats_heartbeat_keeps_gated_values_and_refreshes_uptime() {
        let cfg = StatsReporting::default();
        let a = base_stats();
        let out = step(
            &a,
            &|s| {
                s.temp_c = Some(50.9);
                s.load_1m = a.load_1m + 0.2;
                s.uptime_s = a.uptime_s + 300;
            },
            &cfg,
            Duration::from_secs(300),
        )
        .unwrap();
        assert_eq!((out.temp_c, out.load_1m), (a.temp_c, a.load_1m));
        assert_eq!(out.uptime_s, a.uptime_s + 300);
    }

    #[test]
    fn stats_flag_publishes_at_once_without_refreshing_gated_fields() {
        let cfg = StatsReporting::default();
        let a = base_stats();
        let out = step(
            &a,
            &|s| {
                s.throttled_now = !a.throttled_now;
                s.temp_c = Some(50.9);
                s.mem_used_pct = a.mem_used_pct + 0.4;
            },
            &cfg,
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(out.throttled_now, !a.throttled_now);
        assert_eq!((out.temp_c, out.mem_used_pct), (a.temp_c, a.mem_used_pct));
    }

    /// Fake fans daemon that records every request line and answers with a valid status.
    fn fake_daemon(sock: &Path) -> Arc<Mutex<Vec<String>>> {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::os::unix::net::UnixListener::bind(sock).unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let reply = serde_json::to_string(&fan_status(0, 100, false).unwrap()).unwrap();
        spawn(move || {
            for conn in listener.incoming().flatten() {
                let mut w = conn.try_clone().unwrap();
                for line in BufReader::new(conn).lines().map_while(Result::ok) {
                    lock(&log).push(line);
                    if writeln!(w, "{reply}").is_err() {
                        break;
                    }
                }
            }
        });
        seen
    }

    fn wait_line(seen: &Mutex<Vec<String>>, want: &str) {
        let end = Instant::now() + Duration::from_secs(5);
        while !lock(seen).iter().any(|l| l == want) {
            assert!(Instant::now() < end, "never sent {want}: {:?}", lock(seen));
            sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn fan_window_is_pushed_on_connect_change_and_restore() {
        let d = tempfile::tempdir().unwrap();
        let sock = d.path().join("f.sock");
        let seen = fake_daemon(&sock);
        let data = d.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let s = AppState::new(
            SettingsStore::open(&data),
            FanClient::connect(&sock, Duration::from_millis(20)),
            StatsReader::new(d.path().join("root"), data.clone()),
            LibraryStore::open(&data),
            MediaStore::open(&data),
        );
        let end = Instant::now() + Duration::from_secs(5);
        while s.fans.connected_epoch() == 0 {
            assert!(Instant::now() < end, "no connect");
            sleep(Duration::from_millis(5));
        }
        s.poll(&mut 0);
        wait_line(&seen, r#"{"window_s":10}"#);
        s.patch_telemetry(serde_json::json!({"fans": {"rpm_window_s": 25}}))
            .unwrap();
        wait_line(&seen, r#"{"window_s":25}"#);
        let mut st = s.settings.get();
        st.telemetry.fans.rpm_window_s = 7;
        let b = crate::backup::Backup {
            format: crate::backup::LEGACY_FORMAT,
            app_version: String::new(),
            settings: st,
            library: Default::default(),
            media: vec![],
        };
        crate::backup::import(&s, b).unwrap();
        wait_line(&seen, r#"{"window_s":7}"#);
    }

    #[test]
    fn fan_hysteresis_defaults_validates_patches_and_reaches_daemon() {
        let d = tempfile::tempdir().unwrap();
        let sock = d.path().join("f.sock");
        let seen = fake_daemon(&sock);
        let data = d.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let s = AppState::new(
            SettingsStore::open(&data),
            FanClient::connect(&sock, Duration::from_millis(20)),
            StatsReader::new(d.path().join("root"), data.clone()),
            LibraryStore::open(&data),
            MediaStore::open(&data),
        );
        let end = Instant::now() + Duration::from_secs(5);
        while s.fans.connected_epoch() == 0 {
            assert!(Instant::now() < end, "no connect");
            sleep(Duration::from_millis(5));
        }
        assert_eq!(FanSettings::default().hysteresis_c, 2.0);
        let f = s
            .patch_fan(0, serde_json::json!({"hysteresis_c": 5.5}))
            .unwrap();
        assert_eq!(f.hysteresis_c, 5.5);
        // Other fields are untouched by a merge patch, and the other fan keeps its value.
        assert_eq!(f.curve, FanSettings::default().curve);
        assert_eq!(s.settings.get().fans[1].hysteresis_c, 2.0);
        let end = Instant::now() + Duration::from_secs(5);
        while !lock(&seen)
            .iter()
            .any(|l| l.contains(r#""hysteresis_c":5.5"#))
        {
            assert!(Instant::now() < end, "never sent: {:?}", lock(&seen));
            sleep(Duration::from_millis(5));
        }
        // A curve-only patch keeps it; 0 and 10 are valid; out of range changes nothing.
        let f = s
            .patch_fan(0, serde_json::json!({"mode": {"mode": "auto"}}))
            .unwrap();
        assert_eq!(f.hysteresis_c, 5.5);
        for ok in [0.0, 10.0] {
            let f = s
                .patch_fan(0, serde_json::json!({"hysteresis_c": ok}))
                .unwrap();
            assert_eq!(f.hysteresis_c, ok as f32);
        }
        for bad in [-0.1, 10.1] {
            assert!(s
                .patch_fan(0, serde_json::json!({"hysteresis_c": bad}))
                .is_err());
        }
        assert_eq!(s.settings.get().fans[0].hysteresis_c, 10.0);
        let f = s
            .patch_fan(0, serde_json::json!({"hysteresis_c": null}))
            .unwrap();
        assert_eq!(f.hysteresis_c, 2.0);
    }

    #[test]
    fn telemetry_defaults_validation_and_patch() {
        let d = TelemetrySettings::default();
        assert_eq!(
            (
                d.stats.temp_c_delta,
                d.stats.load_delta,
                d.stats.mem_pct_delta
            ),
            (1.0, 0.25, 0.5)
        );
        assert_eq!(
            (
                d.stats.disk_pct_delta,
                d.stats.heartbeat_s,
                d.fans.rpm_window_s
            ),
            (0.01, 300, 10)
        );
        let dir = tempfile::tempdir().unwrap();
        let s = mk(dir.path());
        let t = s
            .patch_telemetry(serde_json::json!({"stats": {"heartbeat_s": 60}}))
            .unwrap();
        assert_eq!((t.stats.heartbeat_s, t.stats.temp_c_delta), (60, 1.0));
        // Invalid patches change nothing.
        for bad in [
            serde_json::json!({"stats": {"temp_c_delta": 0.05}}),
            serde_json::json!({"stats": {"load_delta": 6}}),
            serde_json::json!({"stats": {"mem_pct_delta": 21}}),
            serde_json::json!({"stats": {"disk_pct_delta": 0.0001}}),
            serde_json::json!({"stats": {"heartbeat_s": 29}}),
            serde_json::json!({"fans": {"rpm_window_s": 1}}),
            serde_json::json!({"fans": {"rpm_window_s": 61}}),
        ] {
            assert!(s.patch_telemetry(bad).is_err());
        }
        assert_eq!(s.settings.get().telemetry, t);
        // null resets a field to its default.
        let t = s
            .patch_telemetry(serde_json::json!({"stats": {"heartbeat_s": null}}))
            .unwrap();
        assert_eq!(t.stats.heartbeat_s, 300);
    }

    fn put(root: &Path, rel: &str, s: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        // atomic replace so a concurrent poll never sees a truncated file
        let tmp = p.with_extension("tmp");
        fs::write(&tmp, s).unwrap();
        fs::rename(&tmp, p).unwrap();
    }

    fn mk(d: &Path) -> Arc<AppState> {
        let root = d.join("root");
        put(&root, "sys/class/thermal/thermal_zone0/temp", "50000\n");
        put(&root, "proc/uptime", "10.0 5.0\n");
        let data = d.join("data");
        fs::create_dir_all(&data).unwrap();
        AppState::new(
            SettingsStore::open(&data),
            FanClient::connect(&d.join("none.sock"), Duration::from_millis(20)),
            StatsReader::new(root, data.clone()),
            LibraryStore::open(&data),
            MediaStore::open(&data),
        )
    }

    const T: Duration = Duration::from_millis(500);

    fn status(signal: u8, ip: &str) -> NetworkStatus {
        serde_json::from_value(serde_json::json!({
            "interface": "wifi", "ssid": "s", "signal_pct": signal, "ipv4": ip,
            "country": null, "timezone": null, "primary": "wifi", "can_choose": true,
            "connections": [{ "interface": "wifi", "connected": true, "in_use": true,
                "ipv4": ip, "ssid": "s", "signal_pct": signal, "saved_ssid": "s" }]
        }))
        .unwrap()
    }

    #[test]
    fn network_events_only_on_real_changes() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        assert!(matches!(sub.recv_timeout(T), Some(Event::Full(f)) if f.network.is_none()));
        for n in [
            status(60, "10.0.0.2"),
            status(60, "10.0.0.2"),
            status(63, "10.0.0.2"),
            status(66, "10.0.0.2"),
            status(66, "10.0.0.3"),
        ] {
            s.set_network(n);
        }
        let got: Vec<_> = sub
            .try_iter()
            .filter_map(|e| match e {
                Event::Network(n) => Some((n.signal_pct, n.connections[0].signal_pct, n.ipv4)),
                _ => None,
            })
            .collect();
        let want = |p: u8, ip: &str| (Some(p), Some(p), Some(ip.to_string()));
        assert_eq!(
            got,
            [
                want(60, "10.0.0.2"),
                want(66, "10.0.0.2"),
                want(66, "10.0.0.3")
            ]
        );
        assert_eq!(s.snapshot().network, Some(status(66, "10.0.0.3")));
    }

    #[test]
    fn a_wifi_strength_change_patches_the_status() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        s.set_wifi_signal(10);
        assert_eq!(s.snapshot().network, None);
        s.set_network(status(60, "10.0.0.2"));
        let sub = s.subscribe();
        sub.recv_timeout(T);
        s.set_wifi_signal(64);
        s.set_wifi_signal(65);
        let got: Vec<_> = sub
            .try_iter()
            .filter(|e| matches!(e, Event::Network(_)))
            .collect();
        assert_eq!(got, [Event::Network(status(65, "10.0.0.2"))]);
    }

    #[test]
    fn lw_live_follows_pushed_blocks() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        let push = |v: serde_json::Value| {
            s.lw_push(&serde_json::from_value(v).unwrap(), false)
                .unwrap();
        };
        push(serde_json::json!({ "ambient": { "lux": 12.2 } }));
        push(serde_json::json!({ "ambient": { "lux": 12.4 } }));
        push(serde_json::json!({ "media": { "title": "t", "artist": "a" } }));
        let got: Vec<_> = sub
            .try_iter()
            .filter_map(|e| match e {
                Event::LwLive(l) => Some((l.lux, l.media.map(|m| m.title))),
                _ => None,
            })
            .collect();
        assert_eq!(got, [(Some(12.0), None), (Some(12.0), Some("t".into()))]);
    }

    #[test]
    fn a_ptp_setting_or_availability_change_is_published_at_once() {
        let a = TimeStatus::default();
        for f in [
            (|t: &mut TimeStatus| t.ptp.enabled = true) as fn(&mut TimeStatus),
            |t| t.ptp.available = true,
        ] {
            let mut b = a.clone();
            f(&mut b);
            assert!(time_key_changed(&a, &b));
        }
    }

    #[test]
    fn subscribe_gets_full_first() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        assert!(matches!(sub.recv_timeout(T), Some(Event::Full(f)) if f.fans.is_none()));
    }

    #[test]
    fn update_publishes_change() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = s.settings.get().panel;
        p.brightness = 40;
        s.set_panel(p.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::Panel(p)));
        let mut st = s.settings.get().strip;
        st.brightness = 30;
        s.set_strip(st.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::Strip(st)));
        let mut bad = s.settings.get().panel;
        bad.brightness = 0;
        assert!(s.set_panel(bad).is_err());
        assert!(sub.try_iter().next().is_none());
        assert!(s.set_fan(2, FanSettings::default()).is_err());
        s.set_fan(1, FanSettings::default()).unwrap();
    }

    #[test]
    fn unchanged_stats_not_republished() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        s.start_pollers(Duration::from_millis(20));
        // wait for the first poll's settled-clock event; the poll holds `live` while it
        // publishes, so taking it afterwards means the poll is done
        std::iter::from_fn(|| sub.recv_timeout(T))
            .find(|e| matches!(e, Event::Time(_)))
            .expect("first time event");
        drop(lock(&s.live));
        sub.try_iter().for_each(drop);
        // uptime ticks and sub-0.5C jitter are ignored
        put(&d.path().join("root"), "proc/uptime", "99.0 5.0\n");
        put(
            &d.path().join("root"),
            "sys/class/thermal/thermal_zone0/temp",
            "50100\n",
        );
        // The poll stores the sample and decides on an event under one `live` hold, so once
        // `/state` shows it, the decision is made.
        let end = Instant::now() + Duration::from_secs(5);
        let fresh = loop {
            let f = s.snapshot().stats;
            if (f.temp_c, f.uptime_s) == (Some(50.1), 99) {
                break f;
            }
            assert!(Instant::now() < end, "poller never picked up the sample");
            sleep(Duration::from_millis(5));
        };
        assert!(sub.try_iter().next().is_none());
        // `/state` still serves the fresh sample while no event fires.
        assert_eq!((fresh.temp_c, fresh.uptime_s), (Some(50.1), 99));
        put(
            &d.path().join("root"),
            "sys/class/thermal/thermal_zone0/temp",
            "60000\n",
        );
        assert!(matches!(sub.recv_timeout(T), Some(Event::Stats(_))));
        s.shutdown();
    }

    #[test]
    fn stats_event_keeps_published_temp_while_state_is_fresh() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        s.start_pollers(Duration::from_millis(20));
        std::iter::from_fn(|| sub.recv_timeout(T))
            .find(|e| matches!(e, Event::Time(_)))
            .expect("first time event");
        drop(lock(&s.live));
        sub.try_iter().for_each(drop);
        let root = d.path().join("root");
        let old = s.snapshot().stats.temp_c;
        assert_eq!(old, Some(50.0));
        put(&root, "sys/class/thermal/thermal_zone0/temp", "50100\n");
        put(&root, "proc/loadavg", "5.00 0.00 0.00 1/1 1\n");
        let Some(Event::Stats(st)) =
            std::iter::from_fn(|| sub.recv_timeout(T)).find(|e| matches!(e, Event::Stats(_)))
        else {
            panic!("stats event");
        };
        assert_eq!(st.load_1m, 5.0);
        assert_eq!(st.temp_c, old);
        assert_eq!(s.snapshot().stats.temp_c, Some(50.1));
        s.shutdown();
    }

    #[test]
    fn stats_values_land_in_output() {
        let cfg = StatsReporting::default();
        let z = Duration::ZERO;
        let a = base_stats();
        let out = step(&a, &|s| s.clock_mhz = a.clock_mhz + 20.0, &cfg, z).unwrap();
        assert_eq!(out.clock_mhz, a.clock_mhz + 20.0);
        let out = step(&a, &|s| s.core_volts = Some(0.95), &cfg, z).unwrap();
        assert_eq!(out.core_volts, Some(0.95));
        let out = step(&a, &|s| s.disk_used_pct = a.disk_used_pct + 0.02, &cfg, z).unwrap();
        assert_eq!(out.disk_used_pct, a.disk_used_pct + 0.02);
        let out = step(&a, &|s| s.temp_c = None, &cfg, z).unwrap();
        assert_eq!(out.temp_c, None);
        let uv = Some(crate::stats::UnderVoltage {
            active: false,
            count: 3,
        });
        let out = step(&a, &|s| s.undervoltage = uv, &cfg, z).unwrap();
        assert_eq!(out.undervoltage, uv);
        let out = step(&a, &|s| s.throttled = Some(5), &cfg, z).unwrap();
        assert_eq!(out.throttled, Some(5));
    }

    #[test]
    fn stats_first_publish_is_the_full_sample() {
        let cfg = StatsReporting::default();
        let a = base_stats();
        assert_eq!(stats_step(None, &a, &cfg, Duration::ZERO), Some(a));
    }

    #[test]
    fn stats_after_full_never_go_back_and_config_change_republishes() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let root = d.path().join("root");
        s.poll(&mut 0);
        // Latest temp drifts below its delta, then a Full is built: it carries 50.4.
        put(&root, "sys/class/thermal/thermal_zone0/temp", "50400\n");
        s.poll(&mut 0);
        let sub = s.subscribe();
        let Some(Event::Full(f)) = sub.recv_timeout(T) else {
            panic!("full");
        };
        assert_eq!(f.stats.temp_c, Some(50.4));
        // A load crossing now carries the Full's temp, not an older one.
        put(&root, "proc/loadavg", "5.00 0.00 0.00 1/1 1\n");
        s.poll(&mut 0);
        let Some(Event::Stats(st)) = sub.try_iter().find(|e| matches!(e, Event::Stats(_))) else {
            panic!("stats event");
        };
        assert_eq!((st.temp_c, st.load_1m), (Some(50.4), 5.0));
        // A telemetry change republishes the full sample on the next poll.
        put(&root, "sys/class/thermal/thermal_zone0/temp", "50600\n");
        s.patch_telemetry(serde_json::json!({"stats": {"temp_c_delta": 2}}))
            .unwrap();
        s.poll(&mut 0);
        let Some(Event::Stats(st)) = sub.try_iter().find(|e| matches!(e, Event::Stats(_))) else {
            panic!("stats event");
        };
        assert_eq!(st.temp_c, Some(50.6));
    }

    #[test]
    fn first_poll_publishes_stats() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        // Subscribing built a Full, so reset as at startup: nothing published yet.
        lock(&s.live).stats_pub.0 = None;
        sub.try_iter().for_each(drop);
        s.poll(&mut 0);
        assert!(sub.try_iter().any(|e| matches!(e, Event::Stats(_))));
    }

    #[test]
    fn slow_subscriber_dropped_others_fine() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let slow = s.subscribe();
        let fast = s.subscribe();
        let mut got = 0;
        for batch in 0..4 {
            for i in 0..50 {
                let mut p = s.settings.get().panel;
                p.brightness = 1 + ((batch * 50 + i) % 100) as u8;
                s.set_panel(p).unwrap();
            }
            got += fast.try_iter().count();
        }
        assert_eq!(got, 201);
        assert_eq!(slow.try_iter().count(), 1);
        assert_eq!(s.bus.receiver_count(), 2);
    }

    #[test]
    fn concurrent_setters_publish_in_order() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        let hs: Vec<_> = (0..8u8)
            .map(|t| {
                let s = s.clone();
                std::thread::spawn(move || {
                    for i in 0..6u8 {
                        let mut p = s.settings.get().panel;
                        p.brightness = 1 + t * 6 + i;
                        s.set_panel(p).unwrap();
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let last = sub.try_iter().last();
        assert_eq!(last, Some(Event::Panel(s.settings.get().panel)));
    }

    #[test]
    fn reinit_interval_follows_panel_reinit_setting() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        s.set_reinit_interval(60);
        assert_eq!(s.reinit_interval(), Some(Duration::from_secs(60)));
        let mut p = s.settings.get().power;
        p.panel_reinit = false;
        s.set_power(p).unwrap();
        assert_eq!(s.reinit_interval(), None);
    }

    #[test]
    fn set_power_publishes_and_snapshot_has_it() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = s.settings.get().power;
        p.j1_budget_a = 6.0;
        s.set_power(p.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::PowerSettings(p.clone())));
        assert_eq!(s.snapshot().power_settings, p);
    }

    #[test]
    fn power_noise_not_published_and_override_expires() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = zero_power();
        p.scale = 0.5;
        s.publish_power(p.clone());
        assert_eq!(sub.recv_timeout(T), Some(Event::Power(p.clone())));
        p.scale = 0.505;
        s.publish_power(p);
        assert!(sub.try_iter().next().is_none());

        let c = Content::Text {
            text: "hi".into(),
            color: crate::models::Rgb { r: 1, g: 2, b: 3 },
        };
        let mut off = s.settings.get().panel;
        off.on = false;
        s.set_panel(off).unwrap();
        sub.recv_timeout(T);
        s.set_panel_override(c.clone(), Duration::from_millis(100));
        let fi = s.frame_inputs();
        assert!(fi.panel.on && fi.shown == Drawable::Content(c.clone()));
        assert!(!s.snapshot().panel.on);
        sleep(Duration::from_millis(150));
        let fi = s.frame_inputs();
        assert!(!fi.panel.on && fi.shown != Drawable::Content(c));
    }

    fn text_page(id: &str) -> Page {
        Page {
            id: id.into(),
            name: id.into(),
            duration_s: 10,
            kind: PageKind::Text {
                text: id.into(),
                color: Rgb { r: 9, g: 9, b: 9 },
                icon: None,
            },
        }
    }

    fn note(t: &str) -> Notification {
        Notification {
            text: Some(t.into()),
            color: Rgb { r: 1, g: 1, b: 1 },
            icon: None,
            image: None,
            duration_s: 30,
            urgent: false,
        }
    }

    #[test]
    fn display_event_when_item_restarts() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let st = |ms| DisplayStatus {
            source: Source::Playlist,
            page: Some("a".into()),
            playlist: Some("l".into()),
            item_remaining_ms: Some(ms),
            ..DisplayStatus::idle()
        };
        s.set_display_status(st(2000));
        assert!(matches!(sub.recv_timeout(T), Some(Event::Display(_))));
        s.set_display_status(st(1000));
        assert!(sub.try_iter().next().is_none());
        s.set_display_status(st(2000));
        assert!(matches!(
            sub.recv_timeout(T),
            Some(Event::Display(d)) if d.item_remaining_ms == Some(2000)
        ));
    }

    #[test]
    fn display_no_event_for_small_rise() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let st = |ms| DisplayStatus {
            source: Source::Playlist,
            page: Some("a".into()),
            playlist: Some("l".into()),
            item_remaining_ms: Some(ms),
            ..DisplayStatus::idle()
        };
        s.set_display_status(st(2000));
        assert!(matches!(sub.recv_timeout(T), Some(Event::Display(_))));
        s.set_display_status(st(2001));
        assert!(sub.try_iter().next().is_none());
    }

    #[test]
    fn display_event_on_change_only() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        for _ in 0..5 {
            s.frame_inputs();
        }
        assert!(sub.try_iter().next().is_none());
        let id = s.notify(note("hi")).unwrap();
        s.frame_inputs();
        let Some(Event::Display(st)) = sub.recv_timeout(T) else {
            panic!("no display event")
        };
        assert_eq!(
            (st.source, st.notification),
            (Source::Notification, Some(id))
        );
        for _ in 0..5 {
            s.frame_inputs();
        }
        assert!(sub.try_iter().next().is_none());
        assert!(s.dismiss(id));
        s.frame_inputs();
        assert!(
            matches!(sub.recv_timeout(T), Some(Event::Display(st)) if st.source == Source::Content)
        );
    }

    #[test]
    fn setup_screen_stays_under_timed_overrides_until_cleared() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let solid = |r| Content::Solid {
            color: Rgb { r, g: 0, b: 0 },
        };
        s.set_setup_screen(Some(solid(1)));
        let t0 = s.frame_inputs().t0;
        s.set_setup_screen(Some(solid(1)));
        assert_eq!(s.frame_inputs().t0, t0);
        assert_eq!(s.frame_inputs().shown, Drawable::Content(solid(1)));
        s.set_panel_override(solid(2), Duration::from_millis(20));
        assert_eq!(s.frame_inputs().shown, Drawable::Content(solid(2)));
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(s.frame_inputs().shown, Drawable::Content(solid(1)));
        s.set_setup_screen(None);
        assert_ne!(s.frame_inputs().shown, Drawable::Content(solid(1)));
    }

    #[test]
    fn override_beats_notification() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        s.notify(note("hi")).unwrap();
        let c = Content::Solid {
            color: Rgb { r: 1, g: 2, b: 3 },
        };
        s.set_panel_override(c.clone(), Duration::from_secs(5));
        let fi = s.frame_inputs();
        assert_eq!(fi.shown, Drawable::Content(c));
        assert_eq!(s.snapshot().display.source, Source::Override);
        s.clear_panel_override();
        assert!(matches!(s.frame_inputs().shown, Drawable::Notification(_)));
    }

    #[test]
    fn look_presets_write_fields_and_hand_edits_make_custom() {
        use crate::models::LwLook;
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let mut lw = s.settings.get().living_window;
        assert_eq!(lw.gallery.look, LwLook::PixelArt);
        lw.gallery.look = LwLook::Vivid;
        lw.gallery.bar_darken = 55; // not covered: kept
        let lw = s.set_lw_settings(lw).unwrap();
        assert_eq!(
            (lw.gallery.look, lw.gallery.saturation),
            (LwLook::Vivid, 1.3)
        );
        assert_eq!(lw.gallery.bar_darken, 55);
        let mut lw = lw;
        lw.gallery.look = LwLook::Natural;
        let lw = s.set_lw_settings(lw).unwrap();
        assert_eq!(lw.gallery.style, crate::models::LwStyle::Faithful);
        assert_eq!(lw.gallery.saturation, 1.0);
        let mut lw = lw;
        lw.gallery.contrast = 1.1;
        let lw = s.set_lw_settings(lw).unwrap();
        assert_eq!(lw.gallery.look, LwLook::Custom);
        let mut lw = lw;
        lw.gallery.look = LwLook::PixelArt;
        let want = crate::models::LwGallery {
            bar_darken: 55,
            ..Default::default()
        };
        assert_eq!(s.set_lw_settings(lw).unwrap().gallery, want);
    }

    #[test]
    fn redundant_disable_changes_nothing() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let mut p = s.settings.get().panel;
        p.content = Content::Page { id: "keep".into() };
        s.settings.update(|x| x.panel = p.clone()).unwrap();
        let mut lw = s.settings.get().living_window;
        lw.enabled = false;
        s.set_lw_settings(lw).unwrap();
        assert_eq!(s.settings.get().panel.content, p.content);
        // true -> false restores saved content.
        let mut lw = s.settings.get().living_window;
        lw.enabled = true;
        s.set_lw_settings(lw.clone()).unwrap();
        let mut q = p.clone();
        q.content = Content::Playlist {
            id: "lw-home".into(),
        };
        s.set_panel(q).unwrap();
        lw.enabled = false;
        s.set_lw_settings(lw).unwrap();
        assert_eq!(s.settings.get().panel.content, p.content);
    }

    #[test]
    fn notify_validates_and_floods() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let mut bad = note("x");
        bad.text = None;
        assert!(matches!(s.notify(bad), Err(NotifyError::Invalid(_))));
        for i in 0..16 {
            s.notify(note(&format!("n{i}"))).unwrap();
        }
        assert!(matches!(s.notify(note("x")), Err(NotifyError::Full(_))));
    }

    #[test]
    fn panel_content_missing_page_422() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let mut p = s.settings.get().panel;
        p.content = Content::Page { id: "nope".into() };
        let before = s.settings.get().panel;
        let Err(SettingsError::Invalid(e)) = s.set_panel(p.clone()) else {
            panic!("accepted")
        };
        assert_eq!(e.field, "content.id");
        assert_eq!(s.settings.get().panel, before);
        p.content = Content::Playlist { id: "nope".into() };
        assert!(s.set_panel(p.clone()).is_err());
        s.library.put_page(text_page("nope"), &|_| true).unwrap();
        p.content = Content::Page { id: "nope".into() };
        assert!(s.set_panel(p).is_ok());
    }

    #[test]
    fn library_event_and_preview() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        s.start_pollers(Duration::from_millis(20));
        let sub = s.subscribe();
        sub.recv_timeout(T);
        s.library.put_page(text_page("a"), &|_| true).unwrap();
        // The first poll may publish the settled clock status first.
        let ev = std::iter::from_fn(|| sub.recv_timeout(T)).find(|e| !matches!(e, Event::Time(_)));
        assert_eq!(ev, Some(Event::Library { revision: 1 }));
        assert_eq!(s.snapshot().library_revision, 1);
        let mut f = Frame::blank();
        f.px[3] = [1, 2, 3];
        s.publish_frame(&f);
        assert_eq!(s.preview_frame(), f);
        s.shutdown();
    }

    #[test]
    fn restore_failure_after_media_step_changes_nothing() {
        use crate::backup::{import_tar, snapshot};
        let d = tempfile::tempdir().unwrap();
        let a = mk(&d.path().join("a"));
        let png = {
            let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([9, 0, 0, 255]));
            let mut o = std::io::Cursor::new(Vec::new());
            img.write_to(&mut o, image::ImageFormat::Png).unwrap();
            o.into_inner()
        };
        let m = a.add_media(&png, "p", false).unwrap();
        a.put_page(Page {
            id: "i".into(),
            name: "i".into(),
            duration_s: 5,
            kind: PageKind::Image {
                media: m.id.clone(),
            },
        })
        .unwrap();
        let mut backup = Vec::new();
        snapshot(&a).write_to(&mut backup).unwrap();

        let b = mk(&d.path().join("b"));

        let other = {
            let img = image::RgbaImage::from_pixel(5, 5, image::Rgba([0, 9, 0, 255]));
            let mut o = std::io::Cursor::new(Vec::new());
            img.write_to(&mut o, image::ImageFormat::Png).unwrap();
            o.into_inner()
        };
        let om = b.add_media(&other, "o", false).unwrap();
        let files = |p: &Path| {
            let mut v: Vec<_> = fs::read_dir(p.join("data/media"))
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            v.sort();
            v
        };
        let bp = d.path().join("b");
        let before = (
            files(&bp),
            b.media.list(),
            b.library.get(),
            b.settings.get(),
        );
        // Make the library write fail: the target of the rename is a non-empty directory.
        let lib = bp.join("data/library.json");
        fs::create_dir_all(lib.join("x")).unwrap();
        let r = import_tar(&b, backup.as_slice());
        assert!(matches!(r, Err(crate::backup::BackupError::Io(_))), "{r:?}");
        assert_eq!(
            (
                files(&bp),
                b.media.list(),
                b.library.get(),
                b.settings.get()
            ),
            before
        );
        assert!(b.media.exists(&om.id) && !b.media.exists(&m.id));
    }

    #[test]
    fn time_event_gate_is_throttled_and_keyed() {
        let t0 = Instant::now();
        let base = TimeStatus::default();
        let last = (base.clone(), t0);
        // identical: never
        assert!(!time_due(&last, &base, t0 + Duration::from_secs(600)));
        // offsets only: throttled to 60 s
        let mut off = base.clone();
        off.offset_ms = Some(1.5);
        off.last_update_s = Some(3);
        assert!(!time_due(&last, &off, t0 + Duration::from_secs(59)));
        assert!(time_due(&last, &off, t0 + Duration::from_secs(60)));
        // key fields: immediate
        let mut k = base.clone();
        k.synced = true;
        assert!(time_due(&last, &k, t0));
        let mut k = base.clone();
        k.server = Some("pool".into());
        assert!(time_due(&last, &k, t0));
        let mut k = base.clone();
        k.ptp.port_state = Some("slave".into());
        assert!(time_due(&last, &k, t0));
        let mut k = base.clone();
        k.ptp.gm_identity = Some("aa".into());
        assert!(time_due(&last, &k, t0));
        let mut k = base;
        k.ptp.state = crate::lw::ptp::PtpState::Ptp;
        assert!(time_due(&last, &k, t0));
    }

    #[test]
    fn lw_settings_event_on_change_only_and_full_has_view() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        let Some(Event::Full(f)) = sub.recv_timeout(T) else {
            panic!("no full")
        };
        let lw = s.settings.get().living_window;
        assert_eq!(f.lw_settings, Some(crate::api::lw_settings_view(&lw)));
        // no change -> no event
        s.set_lw_settings(lw.clone()).unwrap();
        assert!(sub.try_iter().next().is_none());
        let mut n = lw;
        n.enabled = !n.enabled;
        let out = s.set_lw_settings(n).unwrap();
        let evs: Vec<_> = sub.try_iter().collect();
        assert!(evs.contains(&Event::LwSettings(crate::api::lw_settings_view(&out))));
        // patch path emits too, once
        s.patch_lw_settings(serde_json::json!({"enabled": !out.enabled}))
            .unwrap();
        let n = sub
            .try_iter()
            .filter(|e| matches!(e, Event::LwSettings(_)))
            .count();
        assert_eq!(n, 1);
    }

    fn png(r: u8) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([r, 0, 0, 255]));
        let mut o = std::io::Cursor::new(Vec::new());
        img.write_to(&mut o, image::ImageFormat::Png).unwrap();
        o.into_inner()
    }

    #[test]
    fn gallery_rows_follow_the_media_library() {
        use crate::models::{default_gallery_order, LwGalleryRow};
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let a = s.add_media(&png(1), "a", false).unwrap().id;
        let t = s.add_media(&png(2), "t", true).unwrap().id;
        let order = |s: &AppState| s.settings.get().living_window.gallery_order;
        // Unknown and temporary ids are refused.
        for id in [t.as_str(), "nope"] {
            let r = s.patch_lw_settings(serde_json::json!({
                "gallery_order": [{"kind": "media", "id": id, "enabled": true}]
            }));
            assert!(matches!(r, Err(SettingsError::Invalid(_))), "{id}: {r:?}");
        }
        let rows = serde_json::json!({"gallery_order": [
            {"kind": "mosaic", "enabled": true},
            {"kind": "media", "id": a, "enabled": true},
            {"kind": "media", "id": a, "enabled": false},
        ]});
        s.patch_lw_settings(rows.clone()).unwrap();
        assert_eq!(order(&s).len(), 3);
        // Deleting the photo removes its rows and says so.
        let sub = s.subscribe();
        sub.recv_timeout(T).unwrap();
        s.delete_media(&a).unwrap();
        assert_eq!(order(&s), default_gallery_order());
        assert!(sub.try_iter().any(|e| matches!(e, Event::LwSettings(_))));
        // An empty list falls back to the default.
        let out = s
            .patch_lw_settings(serde_json::json!({"gallery_order": []}))
            .unwrap();
        assert_eq!(out.gallery_order, default_gallery_order());
        // A row whose file is gone is dropped on load.
        let b = s.add_media(&png(3), "b", false).unwrap().id;
        let mut lw = s.settings.get().living_window;
        lw.gallery_order = vec![LwGalleryRow::media("gone"), LwGalleryRow::media(&b)];
        s.set_lw_settings(lw).unwrap();
        s.flush();
        drop(sub);
        drop(s);
        let s = mk(d.path());
        assert_eq!(order(&s), [LwGalleryRow::media(&b)]);
    }

    #[test]
    fn restore_drops_gallery_rows_the_backup_has_no_media_for() {
        use crate::backup::{import_tar, snapshot};
        use crate::models::LwGalleryRow;
        let d = tempfile::tempdir().unwrap();
        let a = mk(&d.path().join("a"));
        let m = a.add_media(&png(1), "p", false).unwrap().id;
        let mut lw = a.settings.get().living_window;
        lw.gallery_order = vec![LwGalleryRow::media("gone"), LwGalleryRow::media(&m)];
        a.set_lw_settings(lw).unwrap();
        let mut backup = Vec::new();
        snapshot(&a).write_to(&mut backup).unwrap();
        let b = mk(&d.path().join("b"));
        import_tar(&b, backup.as_slice()).unwrap();
        assert_eq!(
            b.settings.get().living_window.gallery_order,
            [LwGalleryRow::media(&m)]
        );
    }

    #[test]
    fn lw_ride_event_on_estimate_change_only() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut st = LwStatus::default();
        s.publish_lw(&st);
        assert!(sub.try_iter().next().is_none());
        st.est_ftp_w = Some(210);
        s.publish_lw(&st);
        s.publish_lw(&st);
        assert_eq!(
            sub.try_iter().collect::<Vec<_>>(),
            vec![Event::LwRide {
                est_ftp_w: Some(210)
            }]
        );
        st.est_ftp_w = None;
        s.publish_lw(&st);
        assert_eq!(
            sub.try_iter().collect::<Vec<_>>(),
            vec![Event::LwRide { est_ftp_w: None }]
        );
    }

    #[test]
    fn lw_status_cleared_and_announced_when_not_running() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let st = LwStatus {
            events_paused_until: Some(1_800_000_060),
            ..LwStatus::default()
        };
        s.publish_lw(&st);
        assert_eq!(sub.try_iter().count(), 1);
        // Living Window is off in the default settings: the frame clears the status.
        s.frame_inputs();
        assert_eq!(sub.try_iter().collect::<Vec<_>>(), vec![Event::Lw(None)]);
        assert!(lock(&s.live).lw.is_none());
        s.frame_inputs();
        assert!(sub.try_iter().next().is_none(), "announced once");
    }

    #[test]
    fn lw_event_on_scene_or_loop_change_only() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut st = LwStatus::default();
        s.publish_lw(&st);
        assert!(sub.try_iter().next().is_none());
        st.scene = "weather".into();
        s.publish_lw(&st);
        s.publish_lw(&st);
        assert_eq!(
            sub.try_iter().collect::<Vec<_>>(),
            vec![Event::Lw(Some(st.clone()))]
        );
        st.loop_index = Some(1);
        s.publish_lw(&st);
        assert_eq!(sub.try_iter().count(), 1);
        st.render_us_p50 = 5;
        s.publish_lw(&st);
        assert!(sub.try_iter().next().is_none());
        st.events_paused_until = Some(1_800_000_060);
        s.publish_lw(&st);
        s.publish_lw(&st);
        assert_eq!(sub.try_iter().count(), 1);
        st.events_paused_until = None;
        s.publish_lw(&st);
        assert_eq!(sub.try_iter().count(), 1);
    }
}
