//! Pushed data blocks (site, lights, night force, weather). RAM only.

use super::image::ImageStore;
use super::scenes::weather::Overlay;
use super::sky::sky_of;
use super::world::{Sky, Tod, WorldIn, Wx};
use crate::models::{FieldError, LwSite, LwTempUnit};
use crate::pages::LocalTime;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};
use utoipa::ToSchema;

/// Longest accepted string (characters).
pub const MAX_STR: usize = 64;
/// Longest accepted hourly forecast list.
pub const MAX_HOURLY: usize = 24;
/// Longest accepted list in the house/energy/calendar blocks.
pub const MAX_LIST: usize = 8;
/// Half-hour means in `energy.history_48`.
pub const MAX_HISTORY: usize = 48;
const TTL_WEATHER: Duration = Duration::from_secs(3 * 3600);
const TTL_OTHER: Duration = Duration::from_secs(24 * 3600);
const TTL_AIR: Duration = Duration::from_secs(30 * 60);
const TTL_ENERGY: Duration = Duration::from_secs(5 * 60);
const TTL_AMBIENT: Duration = Duration::from_secs(600);
const TTL_MEDIA: Duration = Duration::from_secs(24 * 3600);
/// The ride block expires fast: HA refreshes it every 4 s while the bike is active.
pub const TTL_RIDE: Duration = Duration::from_secs(10);
/// Forecast hour must be this close to now+3 h to count as the "future".
const FUTURE_TOL_S: i64 = 90 * 60;
const CAPTION_WINDOW_S: i64 = 12 * 3600;

fn is_null_str(s: &str) -> bool {
    matches!(s, "unknown" | "unavailable")
}

fn lenient_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(None),
        Value::Number(n) => Ok(n.as_f64()),
        Value::String(s) if is_null_str(&s) => Ok(None),
        Value::String(s) => s.trim().parse().map(Some).map_err(serde::de::Error::custom),
        _ => Err(serde::de::Error::custom("expected a number")),
    }
}

fn lenient_str<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.filter(|s| !is_null_str(s)))
}

fn lenient_bool_value(v: Value) -> Result<Option<bool>, String> {
    match v {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(b)),
        Value::String(s) => match s.as_str() {
            "unknown" | "unavailable" => Ok(None),
            "on" | "true" => Ok(Some(true)),
            "off" | "false" => Ok(Some(false)),
            _ => Err("expected a boolean".into()),
        },
        _ => Err("expected a boolean".into()),
    }
}

fn lenient_bool<'de, D: Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    lenient_bool_value(Value::deserialize(d)?).map_err(serde::de::Error::custom)
}

/// Absent = `None`, `null` = `Some(None)`.
fn double_option<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

fn double_bool<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<bool>>, D::Error> {
    lenient_bool_value(Value::deserialize(d)?)
        .map(Some)
        .map_err(serde::de::Error::custom)
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwToday {
    #[serde(deserialize_with = "lenient_f64")]
    pub hi_c: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub lo_c: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwTomorrow {
    #[serde(deserialize_with = "lenient_str")]
    pub condition: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub hi_c: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwHourly {
    /// RFC 3339 start of the hour.
    pub t: String,
    #[serde(deserialize_with = "lenient_str")]
    pub condition: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub temp_c: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub wind_mph: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub precip_prob: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwWeather {
    /// Home Assistant condition (`sunny`, `rainy`, ...).
    #[serde(deserialize_with = "lenient_str")]
    pub condition: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub temp_c: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub wind_mph: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub wind_bearing: Option<f64>,
    /// Current rain rate, mm/h.
    #[serde(deserialize_with = "lenient_f64")]
    pub precip_mm_h: Option<f64>,
    /// Current visibility, km.
    #[serde(deserialize_with = "lenient_f64")]
    pub visibility_km: Option<f64>,
    pub today: Option<LwToday>,
    pub tomorrow: Option<LwTomorrow>,
    pub hourly: Vec<LwHourly>,
}

/// Wire snapshot. Other blocks are accepted and ignored.
/// PUT: absent blocks are cleared. PATCH: absent blocks are kept, `null` clears.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwSnapshot {
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwSite>)]
    pub site: Option<Option<LwSite>>,
    #[serde(
        deserialize_with = "double_bool",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<bool>)]
    pub lights_on: Option<Option<bool>>,
    #[serde(
        deserialize_with = "double_bool",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<bool>)]
    pub night_force: Option<Option<bool>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwWeather>)]
    pub weather: Option<Option<LwWeather>>,
    /// Home Assistant's unit system; `temp_unit: auto` follows it. `temp` must be `c` or `f`.
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwUnits>)]
    pub units: Option<Option<LwUnits>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwWasher>)]
    pub washer: Option<Option<LwWasher>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwDryer>)]
    pub dryer: Option<Option<LwDryer>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwAir>)]
    pub air: Option<Option<LwAir>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwEnergy>)]
    pub energy: Option<Option<LwEnergy>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwHouse>)]
    pub house: Option<Option<LwHouse>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwCalendar>)]
    pub calendar: Option<Option<LwCalendar>>,
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwAmbient>)]
    pub ambient: Option<Option<LwAmbient>>,
    /// The media player shown by Now Playing.
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwMedia>)]
    pub media: Option<Option<LwMedia>>,
    /// The 3D printer shown by the Printer scene; `null` clears it.
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwPrinter>)]
    pub printer: Option<Option<LwPrinter>>,
    /// The robot vacuum shown by the Vacuum scene; `null` clears it.
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwVacuum>)]
    pub vacuum: Option<Option<LwVacuum>>,
    /// The stationary bike shown by the Ride scene; `null` clears it. Expires after 10 s.
    #[serde(
        deserialize_with = "double_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schema(value_type = Option<LwRide>)]
    pub ride: Option<Option<LwRide>>,
}

/// Units pushed by Home Assistant.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
pub struct LwUnits {
    /// `c` or `f` (not `auto`).
    pub temp: LwTempUnit,
}

/// Washer raw values (HA enum state, program name, seconds and minutes). The washer state
/// machine (`WasherSm`) turns them into a view.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwWasher {
    /// `off|idle|starting|running|paused|user_paused|ending|finished`; free text is kept.
    #[serde(deserialize_with = "lenient_str")]
    pub state: Option<String>,
    /// `detecting...`, `Autosoak 30`, ...
    #[serde(deserialize_with = "lenient_str")]
    pub program: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub elapsed_s: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub time_remaining_min: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub total_min: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwDryer {
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub running: Option<bool>,
    /// RFC 3339 `last_changed` of the running flag.
    #[serde(deserialize_with = "lenient_str")]
    pub since: Option<String>,
}

/// 3D printer. `state` is `prepare|printing|paused|finish|failed`; anything else (or absent) means
/// no job. Temperatures are Celsius; the unit converts for display. The thumbnail arrives separately
/// (`PUT /lw/images/printer`) and is shown only while that slot's revision equals `thumb_rev`.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwPrinter {
    #[serde(deserialize_with = "lenient_str")]
    pub state: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub progress_pct: Option<f64>,
    /// Seconds remaining.
    #[serde(deserialize_with = "lenient_f64")]
    pub eta_s: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub layer: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub layers: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub nozzle_c: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub bed_c: Option<f64>,
    /// Free text (`Heatbed preheating`, ...), at most 64 characters.
    #[serde(deserialize_with = "lenient_str")]
    pub stage: Option<String>,
    #[serde(deserialize_with = "lenient_str")]
    pub error: Option<String>,
    /// Revision of the `printer` image slot that holds this job's thumbnail.
    pub thumb_rev: Option<u64>,
}

/// Stationary bike. `active` alone decides whether a ride is on (idle sensors read unknown, which
/// is null here, never 0). Speed and distance are metric; the unit converts for display. `started`
/// is trusted only while `active`. On the falling edge `distance_km` and `kcal` carry the final
/// values. The block expires after 10 s, so HA refreshes it every 4 s while a ride is on.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwRide {
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub active: Option<bool>,
    #[serde(deserialize_with = "lenient_f64")]
    pub watts: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub cadence_rpm: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub speed_kph: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub distance_km: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub kcal: Option<f64>,
    /// RFC 3339 start of the ride; read only while `active`.
    #[serde(deserialize_with = "lenient_str")]
    pub started: Option<String>,
    /// Recent peak power; the summary's maximum when no samples were taken.
    #[serde(deserialize_with = "lenient_f64")]
    pub peak_w: Option<f64>,
    /// Read only (ignored on input): estimated FTP of the current or last ride, the best 20
    /// minute average times 0.95; null until a ride has lasted 20 minutes.
    pub est_ftp_w: Option<u32>,
}

/// Robot vacuum. `state` is `cleaning|returning|docked|idle|paused|error`; `activity` is
/// `charging|emptying|washing_mop|going_wash|segment` or null.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwVacuum {
    #[serde(deserialize_with = "lenient_str")]
    pub state: Option<String>,
    #[serde(deserialize_with = "lenient_str")]
    pub activity: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub battery_pct: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub area_m2: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub clean_min: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub progress_pct: Option<f64>,
    /// Current room, at most 64 characters.
    #[serde(deserialize_with = "lenient_str")]
    pub room: Option<String>,
    /// Null while healthy; at most 64 characters.
    #[serde(deserialize_with = "lenient_str")]
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwAir {
    #[serde(deserialize_with = "lenient_f64")]
    pub indoor_pm25: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub outdoor_pm25: Option<f64>,
    /// Fan speed 0..100.
    #[serde(deserialize_with = "lenient_f64")]
    pub fan_pct: Option<f64>,
    #[serde(deserialize_with = "lenient_str")]
    pub preset: Option<String>,
    #[serde(deserialize_with = "lenient_f64")]
    pub filter_pct: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwCircuit {
    pub key: String,
    pub label: String,
    #[serde(deserialize_with = "lenient_f64")]
    pub w: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwUps {
    pub name: String,
    #[serde(deserialize_with = "lenient_f64")]
    pub charge_pct: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub load_pct: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub runtime_min: Option<f64>,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub on_battery: Option<bool>,
}

/// Ambient light from an illuminance sensor.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwAmbient {
    #[serde(deserialize_with = "lenient_f64")]
    pub lux: Option<f64>,
}

/// Now Playing. Art arrives separately (`PUT /lw/images/now_playing`); it is shown only while
/// that slot's revision equals `art_rev`.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwMedia {
    /// `playing|paused|idle|off`; free text is kept. Only `playing` is scheduled.
    #[serde(deserialize_with = "lenient_str")]
    pub state: Option<String>,
    pub title: String,
    pub artist: String,
    #[serde(deserialize_with = "lenient_str")]
    pub album: Option<String>,
    /// Track length in seconds; unknown or 0 hides the bar.
    #[serde(deserialize_with = "lenient_f64")]
    pub duration_s: Option<f64>,
    /// Position in seconds at `position_at`.
    #[serde(deserialize_with = "lenient_f64")]
    pub position_s: Option<f64>,
    /// RFC 3339 time `position_s` was measured; the unit advances it while playing.
    #[serde(deserialize_with = "lenient_str")]
    pub position_at: Option<String>,
    /// Revision of the `now_playing` image slot that holds this track's art.
    pub art_rev: Option<u64>,
}

impl LwMedia {
    pub fn playing(&self) -> bool {
        self.state
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("playing"))
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwEnergy {
    #[serde(deserialize_with = "lenient_f64")]
    pub house_w: Option<f64>,
    pub circuits: Vec<LwCircuit>,
    pub ups: Vec<LwUps>,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub on_battery_any: Option<bool>,
    /// Optional seed for the sparkline: up to 48 half-hour means of `house_w`, oldest first.
    pub history_48: Vec<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwLeak {
    pub label: String,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub wet: Option<bool>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwGarage {
    pub label: String,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub open: Option<bool>,
    /// RFC 3339 `last_changed`.
    #[serde(deserialize_with = "lenient_str")]
    pub since: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwWindow {
    pub label: String,
    /// Up to 2 characters shown on the digest card.
    pub initial: String,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub open: Option<bool>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwHouse {
    /// `disarmed|armed_*|pending|triggered`; free text is kept.
    #[serde(deserialize_with = "lenient_str")]
    pub alarm: Option<String>,
    pub leaks: Vec<LwLeak>,
    pub garage: Vec<LwGarage>,
    pub windows: Vec<LwWindow>,
    #[serde(deserialize_with = "lenient_bool")]
    #[schema(value_type = Option<bool>)]
    pub hvac_running: Option<bool>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwCalEvent {
    pub title: String,
    /// RFC 3339, or a date for all-day events.
    pub start: String,
    pub end: String,
    pub all_day: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct LwCalendar {
    /// Next events, soonest first (at most 8 accepted; scenes use 3).
    pub events: Vec<LwCalEvent>,
}

type Stamped<T> = Option<(T, Instant)>;

/// Shared handle to the RAM image store. All clones of the data see the same store; two
/// handles compare equal when they are the same store.
#[derive(Clone, Default)]
pub struct ImageHandle(pub Arc<ImageStore>);

impl PartialEq for ImageHandle {
    fn eq(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.0, &o.0)
    }
}

impl std::fmt::Debug for ImageHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ImageStore(v{})", self.0.version())
    }
}

/// Snapshot of the data pushed by the integration, each block stamped on receipt.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct LwData {
    site: Stamped<LwSite>,
    lights_on: Stamped<bool>,
    night_force: Stamped<bool>,
    weather: Stamped<LwWeather>,
    units: Stamped<LwUnits>,
    washer: Stamped<LwWasher>,
    dryer: Stamped<LwDryer>,
    air: Stamped<LwAir>,
    energy: Stamped<LwEnergy>,
    house: Stamped<LwHouse>,
    calendar: Stamped<LwCalendar>,
    ambient: Stamped<LwAmbient>,
    media: Stamped<LwMedia>,
    printer: Stamped<LwPrinter>,
    vacuum: Stamped<LwVacuum>,
    ride: Stamped<LwRide>,
    /// Current sky with its hysteresis, advanced by each pushed weather block.
    sky: Option<Sky>,
    /// Handle to the RAM image store (shared by every clone; not part of the pushed data).
    pub images: ImageHandle,
}

/// Seconds since each block was received; `None` when absent.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug, Default)]
pub struct LwAges {
    pub site: Option<u64>,
    pub lights_on: Option<u64>,
    pub night_force: Option<u64>,
    pub weather: Option<u64>,
    pub washer: Option<u64>,
    pub dryer: Option<u64>,
    pub air: Option<u64>,
    pub energy: Option<u64>,
    pub house: Option<u64>,
    pub calendar: Option<u64>,
    pub ambient: Option<u64>,
    pub media: Option<u64>,
    pub printer: Option<u64>,
    pub vacuum: Option<u64>,
    pub ride: Option<u64>,
}

/// Weather reduced to what the scenes draw (all temperatures in Celsius).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct WxDerived {
    /// `clear|cloudy|rain|snow|storm`; null when the condition is missing or unknown.
    pub wx: Option<String>,
    /// 0..1 from fog (PM2.5 is not pushed yet).
    pub haze: f64,
    pub wind_mph: Option<f64>,
    /// Forecast hour nearest now+3 h; null when none is within 90 minutes.
    pub future: Option<String>,
    pub future_wind_mph: Option<f64>,
    /// `clear|partly|windy|cloudy|fog|rain|downpour|hail|sleet|snow|lightning|storm`; null when
    /// the condition is missing or unknown.
    pub sky: Option<String>,
    pub temp_c: Option<f64>,
    pub hi_lo_c: Option<[f64; 2]>,
    /// `RAIN 3PM` or the condition word.
    pub caption: Option<String>,
}

fn wx_name(w: Wx) -> &'static str {
    match w {
        Wx::Clear => "clear",
        Wx::Cloudy => "cloudy",
        Wx::Rain => "rain",
        Wx::Snow => "snow",
        Wx::Storm => "storm",
    }
}

/// HA condition -> (wx, fog).
pub fn map_condition(c: &str) -> Option<(Wx, bool)> {
    Some(match c {
        "sunny" | "clear-night" | "windy" | "windy-variant" => (Wx::Clear, false),
        "partlycloudy" | "cloudy" => (Wx::Cloudy, false),
        "fog" => (Wx::Cloudy, true),
        "rainy" | "pouring" | "hail" => (Wx::Rain, false),
        "snowy" | "snowy-rainy" => (Wx::Snow, false),
        "lightning" | "lightning-rainy" | "exceptional" => (Wx::Storm, false),
        _ => return None,
    })
}

/// Haze from outdoor PM2.5 (ug/m3): 0 below 12, 0.5 at 35, 1.0 at 75.
pub fn haze_from_pm25(pm: f64) -> f64 {
    if pm < 12.0 {
        0.0
    } else if pm < 35.0 {
        (pm - 12.0) / 23.0 * 0.5
    } else if pm < 75.0 {
        0.5 + (pm - 35.0) / 40.0 * 0.5
    } else {
        1.0
    }
}

/// Caption of the sky being drawn. At most 13 Mote glyphs: left of the seam.
pub fn now_caption(s: Sky) -> &'static str {
    match s {
        Sky::Clear => "CLEAR",
        Sky::Partly => "PARTLY CLOUDY",
        Sky::Windy => "WINDY",
        Sky::Cloudy => "CLOUDY",
        Sky::Fog => "FOG",
        Sky::Rain => "RAIN NOW",
        Sky::Downpour => "DOWNPOUR",
        Sky::Hail => "HAIL NOW",
        Sky::Sleet => "SLEET NOW",
        Sky::Snow => "SNOW NOW",
        Sky::Lightning => "LIGHTNING",
        Sky::Storm => "STORM NOW",
    }
}

/// The word before a forecast's hour.
fn word(s: Sky) -> &'static str {
    match s {
        Sky::Partly => "PARTLY",
        Sky::Rain => "RAIN",
        Sky::Hail => "HAIL",
        Sky::Sleet => "SLEET",
        Sky::Snow => "SNOW",
        Sky::Storm => "STORM",
        s => now_caption(s),
    }
}

/// The first change of `wx` in the next 12 h (`RAIN 3PM`), otherwise the sky now.
fn caption_of(w: &LwWeather, sky: Sky, now: i64, hour_of: impl Fn(i64) -> u8) -> Option<String> {
    let cur = map_condition(w.condition.as_deref()?)?.0;
    let next = w
        .hourly
        .iter()
        .filter_map(|h| {
            let t = parse_rfc3339(&h.t)?;
            let c = h.condition.as_deref()?;
            let change = t > now && t <= now + CAPTION_WINDOW_S && map_condition(c)?.0 != cur;
            change.then_some((t, c))
        })
        .min_by_key(|h| h.0);
    Some(match next {
        // no wind: a forecast is named by its condition alone
        Some((t, c)) => format!(
            "{} {}",
            word(sky_of(c, None, None, None, None)?),
            hour_label(hour_of(t))
        ),
        None => now_caption(sky).to_string(),
    })
}

fn hour_label(h: u8) -> String {
    let h12 = if h.is_multiple_of(12) { 12 } else { h % 12 };
    format!("{h12}{}", if h < 12 { "AM" } else { "PM" })
}

pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// RFC 3339 -> Unix seconds (fractions dropped).
pub fn parse_rfc3339(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20 || !s.is_ascii() {
        return None;
    }
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        t.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| t.parse().ok())?
    };
    if b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    if b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, sec) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    let mut i = 19;
    if b[i] == b'.' {
        i += 1;
        let st = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == st {
            return None;
        }
    }
    let off = match b.get(i)? {
        b'Z' | b'z' if i + 1 == b.len() => 0,
        sign @ (b'+' | b'-') if i + 6 == b.len() && b[i + 3] == b':' => {
            let (oh, om) = (num(i + 1, i + 3)?, num(i + 4, i + 6)?);
            if oh > 23 || om > 59 {
                return None;
            }
            let v = oh * 3600 + om * 60;
            if *sign == b'+' {
                v
            } else {
                -v
            }
        }
        _ => return None,
    };
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + sec - off)
}

/// Local hour of day for a Unix time (system timezone).
pub fn local_hour(epoch: i64) -> u8 {
    // SAFETY: localtime_r writes only into our tm.
    unsafe {
        let t = epoch as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return ((epoch.rem_euclid(86_400)) / 3600) as u8;
        }
        tm.tm_hour.clamp(0, 23) as u8
    }
}

/// Reduce a weather block at Unix time `utc_s`. `hour_of` maps a Unix time to its local hour.
pub fn derive_weather(
    w: &LwWeather,
    utc_s: f64,
    pm25: Option<f64>,
    hour_of: impl Fn(i64) -> u8,
) -> WxDerived {
    let now = utc_s.floor() as i64;
    let cur = w.condition.as_deref().and_then(map_condition);
    let fog = cur.is_some_and(|c| c.1);
    let haze = (pm25.map_or(0.0, haze_from_pm25) + if fog { 0.3 } else { 0.0 }).clamp(0.0, 1.0);
    let sky = w
        .condition
        .as_deref()
        .and_then(|c| sky_of(c, w.wind_mph, w.precip_mm_h, w.visibility_km, None));
    let hours: Vec<(i64, Wx, Option<f64>)> = w
        .hourly
        .iter()
        .filter_map(|h| {
            let t = parse_rfc3339(&h.t)?;
            let (wx, _) = map_condition(h.condition.as_deref()?)?;
            Some((t, wx, h.wind_mph))
        })
        .collect();
    let want = now + 3 * 3600;
    let fut = hours
        .iter()
        .min_by_key(|h| (h.0 - want).abs())
        .filter(|h| (h.0 - want).abs() <= FUTURE_TOL_S);
    let caption = sky.and_then(|k| caption_of(w, k, now, hour_of));
    WxDerived {
        wx: cur.map(|c| wx_name(c.0).into()),
        haze,
        wind_mph: w.wind_mph,
        future: fut.map(|f| wx_name(f.1).into()),
        future_wind_mph: fut.and_then(|f| f.2),
        sky: sky.map(|k| k.name().into()),
        temp_c: w.temp_c,
        hi_lo_c: w.today.and_then(|t| Some([t.hi_c?, t.lo_c?])),
        caption,
    }
}

fn to_wx(s: &str) -> Option<Wx> {
    Some(match s {
        "clear" => Wx::Clear,
        "cloudy" => Wx::Cloudy,
        "rain" => Wx::Rain,
        "snow" => Wx::Snow,
        "storm" => Wx::Storm,
        _ => return None,
    })
}

fn unit_temp(c: f64, u: LwTempUnit) -> i32 {
    match u {
        LwTempUnit::C | LwTempUnit::Auto => c.round() as i32,
        LwTempUnit::F => (c * 9.0 / 5.0 + 32.0).round() as i32,
    }
}

fn check_str(field: &str, s: &str) -> Result<(), FieldError> {
    if s.chars().count() > MAX_STR {
        return Err(FieldError::new(field, "at most 64 characters"));
    }
    Ok(())
}

fn check_len(field: &str, n: usize, max: usize) -> Result<(), FieldError> {
    if n > max {
        return Err(FieldError::new(field, &format!("at most {max} entries")));
    }
    Ok(())
}

/// Length only: an unparsable time is dropped on apply, not rejected.
fn check_since(field: &str, v: Option<&str>) -> Result<(), FieldError> {
    check_str(field, v.unwrap_or(""))
}

/// Calendar event time: RFC 3339, or `YYYY-MM-DD` (all-day; local midnight is the caller's job,
/// this returns UTC midnight of that date).
pub fn parse_event_time(s: &str) -> Option<i64> {
    if let Some(t) = parse_rfc3339(s) {
        return Some(t);
    }
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let n = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d) * 86_400)
}

fn check_num(field: &str, v: Option<f64>) -> Result<(), FieldError> {
    match v {
        Some(x) if !x.is_finite() => Err(FieldError::new(field, "must be finite")),
        _ => Ok(()),
    }
}

impl LwSnapshot {
    pub fn validate(&self) -> Result<(), FieldError> {
        if let Some(Some(s)) = &self.site {
            if !(-90.0..=90.0).contains(&s.lat) {
                return Err(FieldError::new("site.lat", "must be -90 to 90"));
            }
            if !(-180.0..=180.0).contains(&s.lon) {
                return Err(FieldError::new("site.lon", "must be -180 to 180"));
            }
        }
        if matches!(&self.units, Some(Some(u)) if u.temp == LwTempUnit::Auto) {
            return Err(FieldError::new("units.temp", "must be c or f"));
        }
        if matches!(&self.units, Some(Some(u)) if u.temp == LwTempUnit::Auto) {
            return Err(FieldError::new("units.temp", "must be c or f"));
        }
        if let Some(Some(w)) = &self.weather {
            check_str("weather.condition", w.condition.as_deref().unwrap_or(""))?;
            for (f, v) in [
                ("weather.temp_c", w.temp_c),
                ("weather.wind_mph", w.wind_mph),
                ("weather.wind_bearing", w.wind_bearing),
                ("weather.precip_mm_h", w.precip_mm_h),
                ("weather.visibility_km", w.visibility_km),
            ] {
                check_num(f, v)?;
            }
            if let Some(t) = &w.today {
                check_num("weather.today.hi_c", t.hi_c)?;
                check_num("weather.today.lo_c", t.lo_c)?;
            }
            if let Some(t) = &w.tomorrow {
                check_str(
                    "weather.tomorrow.condition",
                    t.condition.as_deref().unwrap_or(""),
                )?;
                check_num("weather.tomorrow.hi_c", t.hi_c)?;
            }
            if w.hourly.len() > MAX_HOURLY {
                return Err(FieldError::new("weather.hourly", "at most 24 entries"));
            }
            for (i, h) in w.hourly.iter().enumerate() {
                let f = |k: &str| format!("weather.hourly[{i}].{k}");
                check_str(&f("t"), &h.t)?;
                if parse_rfc3339(&h.t).is_none() {
                    return Err(FieldError::new(&f("t"), "must be RFC 3339"));
                }
                check_str(&f("condition"), h.condition.as_deref().unwrap_or(""))?;
                for (k, v) in [
                    ("temp_c", h.temp_c),
                    ("wind_mph", h.wind_mph),
                    ("precip_prob", h.precip_prob),
                ] {
                    check_num(&f(k), v)?;
                }
            }
        }
        if let Some(Some(w)) = &self.washer {
            check_str("washer.state", w.state.as_deref().unwrap_or(""))?;
            check_str("washer.program", w.program.as_deref().unwrap_or(""))?;
            check_num("washer.elapsed_s", w.elapsed_s)?;
            check_num("washer.time_remaining_min", w.time_remaining_min)?;
            check_num("washer.total_min", w.total_min)?;
        }
        if let Some(Some(d)) = &self.dryer {
            check_since("dryer.since", d.since.as_deref())?;
        }
        if let Some(Some(a)) = &self.air {
            check_num("air.indoor_pm25", a.indoor_pm25)?;
            check_num("air.outdoor_pm25", a.outdoor_pm25)?;
            check_num("air.fan_pct", a.fan_pct)?;
            check_num("air.filter_pct", a.filter_pct)?;
            check_str("air.preset", a.preset.as_deref().unwrap_or(""))?;
        }
        if let Some(Some(e)) = &self.energy {
            check_num("energy.house_w", e.house_w)?;
            check_len("energy.circuits", e.circuits.len(), MAX_LIST)?;
            check_len("energy.ups", e.ups.len(), MAX_LIST)?;
            check_len("energy.history_48", e.history_48.len(), MAX_HISTORY)?;
            for (i, c) in e.circuits.iter().enumerate() {
                check_str(&format!("energy.circuits[{i}].key"), &c.key)?;
                check_str(&format!("energy.circuits[{i}].label"), &c.label)?;
                check_num(&format!("energy.circuits[{i}].w"), c.w)?;
            }
            for (i, u) in e.ups.iter().enumerate() {
                check_str(&format!("energy.ups[{i}].name"), &u.name)?;
                let f = |k: &str| format!("energy.ups[{i}].{k}");
                check_num(&f("charge_pct"), u.charge_pct)?;
                check_num(&f("load_pct"), u.load_pct)?;
                check_num(&f("runtime_min"), u.runtime_min)?;
            }
            for (i, v) in e.history_48.iter().enumerate() {
                check_num(&format!("energy.history_48[{i}]"), Some(*v))?;
            }
        }
        if let Some(Some(a)) = &self.ambient {
            check_num("ambient.lux", a.lux)?;
        }
        if let Some(Some(h)) = &self.house {
            check_str("house.alarm", h.alarm.as_deref().unwrap_or(""))?;
            check_len("house.leaks", h.leaks.len(), MAX_LIST)?;
            check_len("house.garage", h.garage.len(), MAX_LIST)?;
            check_len("house.windows", h.windows.len(), MAX_LIST)?;
            for (i, l) in h.leaks.iter().enumerate() {
                check_str(&format!("house.leaks[{i}].label"), &l.label)?;
            }
            for (i, g) in h.garage.iter().enumerate() {
                check_str(&format!("house.garage[{i}].label"), &g.label)?;
                check_since(&format!("house.garage[{i}].since"), g.since.as_deref())?;
            }
            for (i, w) in h.windows.iter().enumerate() {
                check_str(&format!("house.windows[{i}].label"), &w.label)?;
                check_str(&format!("house.windows[{i}].initial"), &w.initial)?;
                if w.initial.chars().count() > 2 {
                    return Err(FieldError::new(
                        &format!("house.windows[{i}].initial"),
                        "at most 2 characters",
                    ));
                }
            }
        }
        if let Some(Some(m)) = &self.media {
            check_str("media.state", m.state.as_deref().unwrap_or(""))?;
            check_str("media.title", &m.title)?;
            check_str("media.artist", &m.artist)?;
            check_str("media.album", m.album.as_deref().unwrap_or(""))?;
            check_str("media.position_at", m.position_at.as_deref().unwrap_or(""))?;
            check_num("media.duration_s", m.duration_s)?;
            check_num("media.position_s", m.position_s)?;
        }
        if let Some(Some(p)) = &self.printer {
            check_str("printer.state", p.state.as_deref().unwrap_or(""))?;
            check_str("printer.stage", p.stage.as_deref().unwrap_or(""))?;
            check_str("printer.error", p.error.as_deref().unwrap_or(""))?;
            for (k, v) in [
                ("progress_pct", p.progress_pct),
                ("eta_s", p.eta_s),
                ("layer", p.layer),
                ("layers", p.layers),
                ("nozzle_c", p.nozzle_c),
                ("bed_c", p.bed_c),
            ] {
                check_num(&format!("printer.{k}"), v)?;
            }
        }
        if let Some(Some(v)) = &self.vacuum {
            check_str("vacuum.state", v.state.as_deref().unwrap_or(""))?;
            check_str("vacuum.activity", v.activity.as_deref().unwrap_or(""))?;
            check_str("vacuum.room", v.room.as_deref().unwrap_or(""))?;
            check_str("vacuum.error", v.error.as_deref().unwrap_or(""))?;
            for (k, x) in [
                ("battery_pct", v.battery_pct),
                ("area_m2", v.area_m2),
                ("clean_min", v.clean_min),
                ("progress_pct", v.progress_pct),
            ] {
                check_num(&format!("vacuum.{k}"), x)?;
            }
        }
        if let Some(Some(r)) = &self.ride {
            check_str("ride.started", r.started.as_deref().unwrap_or(""))?;
            for (k, x) in [
                ("watts", r.watts),
                ("cadence_rpm", r.cadence_rpm),
                ("speed_kph", r.speed_kph),
                ("distance_km", r.distance_km),
                ("kcal", r.kcal),
                ("peak_w", r.peak_w),
            ] {
                check_num(&format!("ride.{k}"), x)?;
            }
        }
        if let Some(Some(c)) = &self.calendar {
            check_len("calendar.events", c.events.len(), MAX_LIST)?;
            for (i, e) in c.events.iter().enumerate() {
                check_str(&format!("calendar.events[{i}].title"), &e.title)?;
                for (k, v) in [("start", &e.start), ("end", &e.end)] {
                    check_str(&format!("calendar.events[{i}].{k}"), v)?;
                }
            }
        }
        Ok(())
    }
}

fn fresh<T>(b: &Stamped<T>, ttl: Duration, now: Instant) -> Option<&T> {
    b.as_ref()
        .filter(|(_, at)| now.saturating_duration_since(*at) < ttl)
        .map(|(v, _)| v)
}

fn age<T>(b: &Stamped<T>, now: Instant) -> Option<u64> {
    b.as_ref()
        .map(|(_, at)| now.saturating_duration_since(*at).as_secs())
}

impl LwData {
    /// Apply a validated snapshot at `now`. `replace` (PUT) clears absent blocks; otherwise
    /// (PATCH) a present block replaces the stored one and `null` clears it.
    pub fn apply(&mut self, s: &LwSnapshot, now: Instant, replace: bool) {
        fn put<T: Clone>(
            slot: &mut Stamped<T>,
            v: &Option<Option<T>>,
            now: Instant,
            replace: bool,
        ) {
            match v {
                Some(Some(x)) => *slot = Some((x.clone(), now)),
                Some(None) => *slot = None,
                None if replace => *slot = None,
                None => {}
            }
        }
        // An expired block holds nothing over.
        let prev = self.sky.filter(|_| self.weather(now).is_some());
        put(&mut self.site, &s.site, now, replace);
        put(&mut self.lights_on, &s.lights_on, now, replace);
        put(&mut self.night_force, &s.night_force, now, replace);
        put(&mut self.weather, &s.weather, now, replace);
        put(&mut self.units, &s.units, now, replace);
        put(&mut self.washer, &s.washer, now, replace);
        put(&mut self.dryer, &s.dryer, now, replace);
        put(&mut self.air, &s.air, now, replace);
        put(&mut self.energy, &s.energy, now, replace);
        put(&mut self.house, &s.house, now, replace);
        put(&mut self.calendar, &s.calendar, now, replace);
        put(&mut self.ambient, &s.ambient, now, replace);
        put(&mut self.media, &s.media, now, replace);
        put(&mut self.printer, &s.printer, now, replace);
        put(&mut self.vacuum, &s.vacuum, now, replace);
        put(&mut self.ride, &s.ride, now, replace);
        self.sanitize();
        if let Some(Some(w)) = &s.weather {
            self.sky = w
                .condition
                .as_deref()
                .and_then(|c| sky_of(c, w.wind_mph, w.precip_mm_h, w.visibility_km, prev));
        }
    }

    /// Out-of-range numbers are clamped; unparsable `since` times become unknown and events with
    /// an unparsable time are dropped, instead of the whole push being rejected.
    fn sanitize(&mut self) {
        let cl = |v: &mut Option<f64>, hi: f64| *v = v.map(|x| x.clamp(0.0, hi));
        if let Some((w, _)) = &mut self.washer {
            cl(&mut w.elapsed_s, 2.0 * 86_400.0);
        }
        if let Some((a, _)) = &mut self.air {
            cl(&mut a.fan_pct, 100.0);
            cl(&mut a.filter_pct, 100.0);
        }
        if let Some((a, _)) = &mut self.ambient {
            cl(&mut a.lux, 200_000.0);
        }
        if let Some((m, _)) = &mut self.media {
            cl(&mut m.duration_s, 86_400.0);
            cl(&mut m.position_s, 86_400.0);
            if m.position_at
                .as_deref()
                .is_some_and(|v| parse_rfc3339(v).is_none())
            {
                m.position_at = None;
            }
        }
        if let Some((p, _)) = &mut self.printer {
            cl(&mut p.progress_pct, 100.0);
            cl(&mut p.eta_s, 359_940.0);
            cl(&mut p.layer, 99_999.0);
            cl(&mut p.layers, 99_999.0);
            p.nozzle_c = p.nozzle_c.map(|x| x.clamp(-50.0, 999.0));
            p.bed_c = p.bed_c.map(|x| x.clamp(-50.0, 999.0));
        }
        if let Some((v, _)) = &mut self.vacuum {
            cl(&mut v.battery_pct, 100.0);
            cl(&mut v.area_m2, 9_999.0);
            cl(&mut v.clean_min, 5_999.0);
            cl(&mut v.progress_pct, 100.0);
        }
        if let Some((r, _)) = &mut self.ride {
            cl(&mut r.watts, 3_000.0);
            cl(&mut r.cadence_rpm, 250.0);
            cl(&mut r.speed_kph, 400.0);
            cl(&mut r.distance_km, 9_999.0);
            cl(&mut r.kcal, 99_999.0);
            cl(&mut r.peak_w, 3_000.0);
            r.est_ftp_w = None;
            if r.started
                .as_deref()
                .is_some_and(|v| parse_rfc3339(v).is_none())
            {
                r.started = None;
            }
        }
        if let Some((e, _)) = &mut self.energy {
            cl(&mut e.house_w, 100_000.0);
            for u in &mut e.ups {
                cl(&mut u.charge_pct, 100.0);
                cl(&mut u.load_pct, 150.0);
            }
        }
        let bad = |s: &Option<String>| {
            s.as_deref()
                .is_some_and(|v| !v.is_empty() && parse_rfc3339(v).is_none())
        };
        if let Some((d, _)) = &mut self.dryer {
            if bad(&d.since) {
                d.since = None;
            }
        }
        if let Some((h, _)) = &mut self.house {
            for g in &mut h.garage {
                if bad(&g.since) {
                    g.since = None;
                }
            }
        }
        if let Some((c, _)) = &mut self.calendar {
            c.events.retain(|e| {
                parse_event_time(&e.start).is_some() && parse_event_time(&e.end).is_some()
            });
        }
    }

    /// Unit system last pushed by Home Assistant.
    pub fn units(&self, now: Instant) -> Option<LwTempUnit> {
        fresh(&self.units, TTL_OTHER, now).map(|u| u.temp)
    }

    pub fn site(&self, now: Instant) -> Option<LwSite> {
        fresh(&self.site, TTL_OTHER, now).copied()
    }

    pub fn lights_on(&self, now: Instant) -> Option<bool> {
        fresh(&self.lights_on, TTL_OTHER, now).copied()
    }

    /// False when absent or expired.
    pub fn night_force(&self, now: Instant) -> bool {
        fresh(&self.night_force, TTL_OTHER, now)
            .copied()
            .unwrap_or(false)
    }

    /// Unexpired weather block.
    pub fn weather(&self, now: Instant) -> Option<&LwWeather> {
        fresh(&self.weather, TTL_WEATHER, now)
    }

    /// Unexpired `washer` block.
    pub fn washer(&self, now: Instant) -> Option<&LwWasher> {
        fresh(&self.washer, TTL_OTHER, now)
    }

    /// Unexpired `dryer` block.
    pub fn dryer(&self, now: Instant) -> Option<&LwDryer> {
        fresh(&self.dryer, TTL_OTHER, now)
    }

    /// Unexpired `printer` block.
    pub fn printer(&self, now: Instant) -> Option<&LwPrinter> {
        fresh(&self.printer, TTL_OTHER, now)
    }

    /// Unexpired `vacuum` block.
    pub fn vacuum(&self, now: Instant) -> Option<&LwVacuum> {
        fresh(&self.vacuum, TTL_OTHER, now)
    }

    /// Unexpired `ride` block (10 s).
    pub fn ride(&self, now: Instant) -> Option<&LwRide> {
        fresh(&self.ride, TTL_RIDE, now)
    }

    /// Unexpired `air` block.
    pub fn air(&self, now: Instant) -> Option<&LwAir> {
        fresh(&self.air, TTL_AIR, now)
    }

    /// Unexpired `energy` block.
    pub fn energy(&self, now: Instant) -> Option<&LwEnergy> {
        fresh(&self.energy, TTL_ENERGY, now)
    }

    /// Fresh ambient illuminance in lux.
    pub fn ambient_lux(&self, now: Instant) -> Option<f64> {
        fresh(&self.ambient, TTL_AMBIENT, now).and_then(|a| a.lux)
    }

    /// Unexpired `house` block.
    pub fn house(&self, now: Instant) -> Option<&LwHouse> {
        fresh(&self.house, TTL_OTHER, now)
    }

    /// Unexpired `media` block and seconds since it was received.
    pub fn media(&self, now: Instant) -> Option<(&LwMedia, f64)> {
        let (m, at) = self.media.as_ref()?;
        let age = now.saturating_duration_since(*at);
        (age < TTL_MEDIA).then_some((m, age.as_secs_f64()))
    }

    /// Unexpired `calendar` block.
    pub fn calendar(&self, now: Instant) -> Option<&LwCalendar> {
        fresh(&self.calendar, TTL_OTHER, now)
    }

    pub fn ages(&self, now: Instant) -> LwAges {
        LwAges {
            site: age(&self.site, now),
            lights_on: age(&self.lights_on, now),
            night_force: age(&self.night_force, now),
            weather: age(&self.weather, now),
            washer: age(&self.washer, now),
            dryer: age(&self.dryer, now),
            air: age(&self.air, now),
            energy: age(&self.energy, now),
            house: age(&self.house, now),
            calendar: age(&self.calendar, now),
            ambient: age(&self.ambient, now),
            media: age(&self.media, now),
            printer: age(&self.printer, now),
            vacuum: age(&self.vacuum, now),
            ride: age(&self.ride, now),
        }
    }

    /// Raw stored blocks (including expired ones) as a snapshot, for `GET /lw/state`.
    pub fn raw(&self) -> LwSnapshot {
        LwSnapshot {
            site: self.site.map(|(v, _)| Some(v)),
            lights_on: self.lights_on.map(|(v, _)| Some(v)),
            night_force: self.night_force.map(|(v, _)| Some(v)),
            weather: self.weather.clone().map(|(v, _)| Some(v)),
            units: self.units.map(|(v, _)| Some(v)),
            washer: self.washer.clone().map(|(v, _)| Some(v)),
            dryer: self.dryer.clone().map(|(v, _)| Some(v)),
            air: self.air.clone().map(|(v, _)| Some(v)),
            energy: self.energy.clone().map(|(v, _)| Some(v)),
            house: self.house.clone().map(|(v, _)| Some(v)),
            calendar: self.calendar.clone().map(|(v, _)| Some(v)),
            ambient: self.ambient.clone().map(|(v, _)| Some(v)),
            media: self.media.clone().map(|(v, _)| Some(v)),
            printer: self.printer.clone().map(|(v, _)| Some(v)),
            vacuum: self.vacuum.clone().map(|(v, _)| Some(v)),
            ride: self.ride.clone().map(|(v, _)| Some(v)),
        }
    }

    /// Derived weather at `utc_s` (None when the weather block is absent or expired).
    pub fn derived(&self, now: Instant, utc_s: f64) -> Option<WxDerived> {
        let w = self.weather(now)?;
        let mut d = derive_weather(w, utc_s, None, local_hour);
        d.sky = self.sky.map(|k| k.name().into());
        // the caption names the held sky, not the one without hysteresis
        d.caption = self
            .sky
            .and_then(|k| caption_of(w, k, utc_s.floor() as i64, local_hour));
        Some(d)
    }

    /// World inputs for the skyline scenes. `tod` comes from the ephemeris.
    pub fn world_in(&self, now: Instant, utc_s: f64, tod: Tod) -> WorldIn {
        let d = self.derived(now, utc_s);
        WorldIn {
            tod: Some(tod),
            wx: d.as_ref().and_then(|d| d.wx.as_deref()).and_then(to_wx),
            wind: d.as_ref().and_then(|d| d.wind_mph),
            haze: d.as_ref().map(|d| d.haze),
            lights: self.lights_on(now),
            future: d.as_ref().and_then(|d| d.future.as_deref()).and_then(to_wx),
            future_wind: d.as_ref().and_then(|d| d.future_wind_mph),
            sky: d
                .as_ref()
                .and_then(|d| d.sky.as_deref())
                .and_then(Sky::parse),
        }
    }

    /// Clock/temperature overlay. No weather: `temp` and `hi_lo` are `None`, caption empty.
    pub fn overlay(&self, now: Instant, utc_s: f64, unit: LwTempUnit, local: LocalTime) -> Overlay {
        let d = self.derived(now, utc_s);
        let wx = d.as_ref().and_then(|d| d.wx.as_deref()).and_then(to_wx);
        let fut = d.as_ref().and_then(|d| d.future.as_deref()).and_then(to_wx);
        Overlay {
            hh: i32::from(local.hour),
            mm: i32::from(local.minute),
            ss: i32::from(local.second),
            frac: utc_s.rem_euclid(1.0),
            temp: d
                .as_ref()
                .and_then(|d| d.temp_c)
                .map(|c| unit_temp(c, unit)),
            temp_c: d.as_ref().and_then(|d| d.temp_c),
            hi_lo: d
                .as_ref()
                .and_then(|d| d.hi_lo_c)
                .map(|[h, l]| (unit_temp(h, unit), unit_temp(l, unit))),
            caption: d.and_then(|d| d.caption).unwrap_or_default(),
            future: fut.is_some() && fut != wx,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_767_268_800; // 2026-01-01T12:00:00Z
    fn utc_hour(e: i64) -> u8 {
        (e.rem_euclid(86_400) / 3600) as u8
    }
    fn hr(off_h: i64, c: &str) -> LwHourly {
        LwHourly {
            t: rfc(T0 + off_h * 3600),
            condition: Some(c.into()),
            wind_mph: Some(5.0 + off_h as f64),
            ..Default::default()
        }
    }
    fn rfc(e: i64) -> String {
        let d = e.div_euclid(86_400);
        let s = e.rem_euclid(86_400);
        // Only valid inside January 2026 for these tests.
        let day = d - days_from_civil(2026, 1, 1) + 1;
        format!(
            "2026-01-{day:02}T{:02}:{:02}:{:02}Z",
            s / 3600,
            s % 3600 / 60,
            s % 60
        )
    }
    fn wx(c: &str, hourly: Vec<LwHourly>) -> LwWeather {
        LwWeather {
            condition: Some(c.into()),
            hourly,
            ..Default::default()
        }
    }

    #[test]
    fn rfc3339_parse() {
        assert_eq!(parse_rfc3339("2026-01-01T12:00:00Z"), Some(T0));
        assert_eq!(parse_rfc3339("2026-01-01T12:00:00+00:00"), Some(T0));
        assert_eq!(parse_rfc3339("2026-01-01T07:00:00-05:00"), Some(T0));
        assert_eq!(parse_rfc3339("2026-01-01T12:00:00.250Z"), Some(T0));
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        for bad in [
            "",
            "2026-01-01",
            "2026-13-01T00:00:00Z",
            "2026-01-01T12:00:00",
            "x",
        ] {
            assert_eq!(parse_rfc3339(bad), None, "{bad}");
        }
    }

    #[test]
    fn wx_map_table() {
        use Wx::*;
        for (c, w, fog) in [
            ("sunny", Clear, false),
            ("clear-night", Clear, false),
            ("windy", Clear, false),
            ("windy-variant", Clear, false),
            ("partlycloudy", Cloudy, false),
            ("cloudy", Cloudy, false),
            ("fog", Cloudy, true),
            ("rainy", Rain, false),
            ("pouring", Rain, false),
            ("hail", Rain, false),
            ("snowy", Snow, false),
            ("snowy-rainy", Snow, false),
            ("lightning", Storm, false),
            ("lightning-rainy", Storm, false),
            ("exceptional", Storm, false),
        ] {
            assert_eq!(map_condition(c), Some((w, fog)), "{c}");
        }
        assert_eq!(map_condition("bogus"), None);
    }

    #[test]
    fn haze_table() {
        for (pm, h) in [
            (0.0, 0.0),
            (11.9, 0.0),
            (12.0, 0.0),
            (35.0, 0.5),
            (55.0, 0.75),
            (75.0, 1.0),
            (300.0, 1.0),
        ] {
            assert!((haze_from_pm25(pm) - h).abs() < 1e-9, "{pm}");
        }
        let fog = derive_weather(&wx("fog", vec![]), T0 as f64, None, utc_hour);
        assert!((fog.haze - 0.3).abs() < 1e-9);
        let both = derive_weather(&wx("fog", vec![]), T0 as f64, Some(75.0), utc_hour);
        assert_eq!(both.haze, 1.0);
        let clear = derive_weather(&wx("sunny", vec![]), T0 as f64, None, utc_hour);
        assert_eq!(clear.haze, 0.0);
    }

    #[test]
    fn future_nearest_three_hours() {
        let w = wx(
            "sunny",
            vec![
                hr(1, "sunny"),
                hr(2, "cloudy"),
                hr(4, "rainy"),
                hr(8, "snowy"),
            ],
        );
        let d = derive_weather(&w, T0 as f64, None, utc_hour);
        // +2h and +4h are equally near +3h; min_by_key keeps the first.
        assert_eq!(d.future.as_deref(), Some("cloudy"));
        let w = wx(
            "sunny",
            vec![hr(1, "sunny"), hr(3, "rainy"), hr(8, "snowy")],
        );
        let d = derive_weather(&w, T0 as f64 + 600.0, None, utc_hour);
        assert_eq!(d.future.as_deref(), Some("rain"));
        assert_eq!(d.future_wind_mph, Some(8.0));
        let far = wx("sunny", vec![hr(8, "snowy")]);
        assert_eq!(derive_weather(&far, T0 as f64, None, utc_hour).future, None);
        assert_eq!(
            derive_weather(&wx("sunny", vec![]), T0 as f64, None, utc_hour).future,
            None
        );
    }

    #[test]
    fn caption_rules() {
        let w = wx(
            "sunny",
            vec![hr(1, "sunny"), hr(3, "rainy"), hr(5, "snowy")],
        );
        let d = derive_weather(&w, T0 as f64, None, utc_hour);
        assert_eq!(d.caption.as_deref(), Some("RAIN 3PM"));
        // Change beyond 12 h is ignored.
        let w = wx("rainy", vec![hr(2, "rainy"), hr(13, "sunny")]);
        let d = derive_weather(&w, T0 as f64, None, utc_hour);
        assert_eq!(d.caption.as_deref(), Some("RAIN NOW"));
        // Past hours do not count; midnight and noon labels.
        let w = wx("cloudy", vec![hr(-2, "sunny"), hr(13, "sunny")]);
        assert_eq!(
            derive_weather(&w, T0 as f64, None, utc_hour)
                .caption
                .as_deref(),
            Some("CLOUDY")
        );
        let w = wx("cloudy", vec![hr(11, "snowy")]);
        assert_eq!(
            derive_weather(&w, T0 as f64, None, utc_hour)
                .caption
                .as_deref(),
            Some("SNOW 11PM")
        );
        assert_eq!(hour_label(0), "12AM");
        assert_eq!(hour_label(12), "12PM");
        assert_eq!(hour_label(9), "9AM");
        // First change wins even if a later hour changes again.
        let w = wx("sunny", vec![hr(4, "pouring"), hr(2, "partlycloudy")]);
        assert_eq!(
            derive_weather(&w, T0 as f64, None, utc_hour)
                .caption
                .as_deref(),
            Some("PARTLY 2PM")
        );
        // Unknown current condition: no caption, no wx.
        let d = derive_weather(&wx("bogus", vec![]), T0 as f64, None, utc_hour);
        assert_eq!((d.wx, d.caption), (None, None));
    }

    #[test]
    fn now_captions_follow_the_sky() {
        let cap = |c: &str, precip: Option<f64>| {
            let mut w = wx(c, vec![]);
            w.precip_mm_h = precip;
            derive_weather(&w, T0 as f64, None, utc_hour).caption
        };
        for (c, precip, want) in [
            ("sunny", None, "CLEAR"),
            ("partlycloudy", None, "PARTLY CLOUDY"),
            ("windy", None, "WINDY"),
            ("cloudy", None, "CLOUDY"),
            ("fog", None, "FOG"),
            ("rainy", None, "RAIN NOW"),
            ("pouring", None, "DOWNPOUR"),
            ("hail", None, "HAIL NOW"),
            ("snowy-rainy", None, "SLEET NOW"),
            ("snowy", None, "SNOW NOW"),
            ("lightning", Some(0.0), "LIGHTNING"),
            ("lightning-rainy", None, "STORM NOW"),
        ] {
            assert_eq!(cap(c, precip).as_deref(), Some(want), "{c}");
        }
        // Forecast words are as true, on the same change of `wx` as before.
        for (c, want) in [
            ("partlycloudy", "PARTLY 2PM"),
            ("fog", "FOG 2PM"),
            ("pouring", "DOWNPOUR 2PM"),
            ("snowy-rainy", "SLEET 2PM"),
        ] {
            let d = derive_weather(&wx("sunny", vec![hr(2, c)]), T0 as f64, None, utc_hour);
            assert_eq!(d.caption.as_deref(), Some(want), "{c}");
        }
    }

    #[test]
    fn now_caption_keeps_the_hysteresis_of_the_sky() {
        let (mut data, t0) = (LwData::default(), Instant::now());
        for (wind, want) in [(20.0, "WINDY"), (17.0, "WINDY"), (15.0, "CLOUDY")] {
            let mut w = wx("cloudy", vec![]);
            w.wind_mph = Some(wind);
            data.apply(
                &LwSnapshot {
                    weather: Some(Some(w)),
                    ..Default::default()
                },
                t0,
                true,
            );
            assert_eq!(
                data.derived(t0, T0 as f64).unwrap().caption.as_deref(),
                Some(want),
                "{wind}"
            );
        }
    }

    #[test]
    fn hi_lo_and_units() {
        let mut w = wx("sunny", vec![]);
        w.temp_c = Some(12.4);
        w.today = Some(LwToday {
            hi_c: Some(17.0),
            lo_c: Some(9.0),
        });
        let t0 = Instant::now();
        let mut data = LwData::default();
        data.apply(
            &LwSnapshot {
                weather: Some(Some(w.clone())),
                ..Default::default()
            },
            t0,
            true,
        );
        let local = LocalTime {
            year: 2026,
            month: 1,
            day: 1,
            weekday: 4,
            hour: 7,
            minute: 5,
            second: 9,
        };
        let o = data.overlay(t0, T0 as f64, LwTempUnit::C, local);
        assert_eq!(
            (o.temp, o.hi_lo, o.hh, o.mm, o.ss),
            (Some(12), Some((17, 9)), 7, 5, 9)
        );
        let o = data.overlay(t0, T0 as f64, LwTempUnit::F, local);
        assert_eq!((o.temp, o.hi_lo), (Some(54), Some((63, 48))));
        // Missing hi or lo: no H/L.
        w.today = Some(LwToday {
            hi_c: Some(17.0),
            lo_c: None,
        });
        assert_eq!(derive_weather(&w, T0 as f64, None, utc_hour).hi_lo_c, None);
        // No weather: placeholders.
        let o = LwData::default().overlay(t0, T0 as f64, LwTempUnit::C, local);
        assert_eq!(
            (o.temp, o.hi_lo, o.caption.as_str(), o.future),
            (None, None, "", false)
        );
    }

    #[test]
    fn world_in_maps_blocks() {
        let t0 = Instant::now();
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                lights_on: Some(Some(true)),
                weather: Some(Some(wx("fog", vec![hr(3, "rainy")]))),
                ..Default::default()
            },
            t0,
            true,
        );
        let w = d.world_in(t0, T0 as f64, Tod::Dusk);
        assert_eq!(
            (w.wx, w.future, w.lights, w.tod),
            (
                Some(Wx::Cloudy),
                Some(Wx::Rain),
                Some(true),
                Some(Tod::Dusk)
            )
        );
        assert!((w.haze.unwrap() - 0.3).abs() < 1e-9);
        let e = LwData::default().world_in(t0, T0 as f64, Tod::Day);
        assert_eq!((e.wx, e.haze, e.lights, e.future), (None, None, None, None));
    }

    #[test]
    fn sky_holds_between_pushes_and_resets_after_expiry() {
        let t0 = Instant::now();
        let mut d = LwData::default();
        let push = |d: &mut LwData, at: Instant, wind: f64| {
            let w = LwWeather {
                wind_mph: Some(wind),
                ..wx("sunny", vec![])
            };
            let s = LwSnapshot {
                weather: Some(Some(w)),
                ..Default::default()
            };
            d.apply(&s, at, false);
            d.world_in(at, T0 as f64, Tod::Day)
        };
        assert_eq!(push(&mut d, t0, 17.0).sky, Some(Sky::Clear));
        let w = push(&mut d, t0, 22.0);
        assert_eq!((w.sky, w.wx), (Some(Sky::Windy), Some(Wx::Clear)));
        assert_eq!(push(&mut d, t0, 17.0).sky, Some(Sky::Windy));
        assert_eq!(
            d.derived(t0, T0 as f64).unwrap().sky.as_deref(),
            Some("windy")
        );
        // A push without weather keeps it.
        d.apply(&LwSnapshot::default(), t0, false);
        assert_eq!(d.world_in(t0, T0 as f64, Tod::Day).sky, Some(Sky::Windy));
        let later = t0 + TTL_WEATHER;
        assert_eq!(push(&mut d, later, 17.0).sky, Some(Sky::Clear));
    }

    #[test]
    fn rain_rate_and_visibility_are_lenient_and_optional() {
        let s: LwSnapshot = serde_json::from_str(
            r#"{"weather":{"condition":"rainy","precip_mm_h":"8","visibility_km":"unavailable"}}"#,
        )
        .unwrap();
        s.validate().unwrap();
        let w = s.weather.unwrap().unwrap();
        assert_eq!((w.precip_mm_h, w.visibility_km), (Some(8.0), None));
        let d = derive_weather(&w, T0 as f64, None, utc_hour);
        assert_eq!(
            (d.wx.as_deref(), d.sky.as_deref()),
            (Some("rain"), Some("downpour"))
        );
        let old: LwWeather = serde_json::from_str(r#"{"condition":"rainy"}"#).unwrap();
        assert_eq!((old.precip_mm_h, old.visibility_km), (None, None));
        let mut bad = wx("sunny", vec![]);
        bad.visibility_km = Some(f64::NAN);
        let bad = LwSnapshot {
            weather: Some(Some(bad)),
            ..Default::default()
        };
        assert_eq!(bad.validate().unwrap_err().field, "weather.visibility_km");
    }

    #[test]
    fn ttl_expiry() {
        let t0 = Instant::now();
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                site: Some(Some(LwSite { lat: 1.0, lon: 2.0 })),
                night_force: Some(Some(true)),
                weather: Some(Some(wx("sunny", vec![]))),
                ..Default::default()
            },
            t0,
            true,
        );
        let h = |n: u64| t0 + Duration::from_secs(n * 3600);
        assert!(d.weather(h(2)).is_some() && d.weather(h(3)).is_none());
        assert!(d.site(h(23)).is_some() && d.site(h(24)).is_none());
        assert!(d.night_force(h(23)) && !d.night_force(h(24)));
        assert_eq!(d.ages(h(2)).weather, Some(7200));
        assert_eq!(d.derived(h(3), T0 as f64), None);
    }

    #[test]
    fn patch_put_semantics() {
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_secs(5);
        let full = LwSnapshot {
            site: Some(Some(LwSite { lat: 1.0, lon: 2.0 })),
            lights_on: Some(Some(true)),
            weather: Some(Some(wx("sunny", vec![]))),
            ..Default::default()
        };
        let mut d = LwData::default();
        d.apply(&full, t0, true);
        // PATCH: absent kept, present replaced (new stamp), null cleared.
        let p: LwSnapshot =
            serde_json::from_str(r#"{"lights_on": false, "weather": null, "extra": {"x":1}}"#)
                .unwrap();
        d.apply(&p, t1, false);
        assert_eq!(d.lights_on(t1), Some(false));
        assert_eq!(d.ages(t1).lights_on, Some(0));
        assert!(d.site(t1).is_some());
        assert!(d.weather(t1).is_none());
        // PUT: absent cleared.
        let put: LwSnapshot = serde_json::from_str(r#"{"night_force": true}"#).unwrap();
        d.apply(&put, t1, true);
        assert!(d.site(t1).is_none() && d.lights_on(t1).is_none() && d.night_force(t1));
    }

    #[test]
    fn unknown_unavailable_are_null() {
        let s: LwSnapshot = serde_json::from_str(
            r#"{"lights_on":"unavailable","night_force":"unknown",
                "weather":{"condition":"unknown","temp_c":"unavailable","wind_mph":"7.5",
                "today":{"hi_c":"unknown","lo_c":3},
                "hourly":[{"t":"2026-01-01T12:00:00Z","condition":"unavailable","temp_c":"unknown"}]}}"#,
        )
        .unwrap();
        assert_eq!((s.lights_on, s.night_force), (Some(None), Some(None)));
        let w = s.weather.unwrap().unwrap();
        assert_eq!((w.condition, w.temp_c, w.wind_mph), (None, None, Some(7.5)));
        assert_eq!(w.today.unwrap().hi_c, None);
        assert_eq!(w.hourly[0].condition, None);
        assert!(serde_json::from_str::<LwSnapshot>(r#"{"weather":{"temp_c":"hot"}}"#).is_err());
    }

    #[test]
    fn pushed_units_feed_auto_and_reject_auto() {
        let now = Instant::now();
        let mut d = LwData::default();
        assert_eq!(d.units(now), None);
        let snap = LwSnapshot {
            units: Some(Some(LwUnits {
                temp: LwTempUnit::F,
            })),
            ..Default::default()
        };
        snap.validate().unwrap();
        d.apply(&snap, now, false);
        assert_eq!(d.units(now), Some(LwTempUnit::F));
        assert_eq!(LwTempUnit::Auto.resolve(d.units(now)), LwTempUnit::F);
        let bad = LwSnapshot {
            units: Some(Some(LwUnits {
                temp: LwTempUnit::Auto,
            })),
            ..Default::default()
        };
        assert_eq!(bad.validate().unwrap_err().field, "units.temp");
    }

    #[test]
    fn validation_limits() {
        let ok = |w: LwWeather| LwSnapshot {
            weather: Some(Some(w)),
            ..Default::default()
        };
        assert!(ok(wx("sunny", vec![hr(1, "sunny")])).validate().is_ok());
        let long = "x".repeat(65);
        assert_eq!(
            ok(wx(&long, vec![])).validate().unwrap_err().field,
            "weather.condition"
        );
        let many: Vec<_> = (0..25).map(|_| hr(1, "sunny")).collect();
        assert_eq!(
            ok(wx("sunny", many)).validate().unwrap_err().field,
            "weather.hourly"
        );
        let mut bad = hr(1, "sunny");
        bad.t = "nope".into();
        assert_eq!(
            ok(wx("sunny", vec![bad])).validate().unwrap_err().field,
            "weather.hourly[0].t"
        );
        let s = LwSnapshot {
            site: Some(Some(LwSite {
                lat: 91.0,
                lon: 0.0,
            })),
            ..Default::default()
        };
        assert_eq!(s.validate().unwrap_err().field, "site.lat");
    }

    #[test]
    fn ambient_ttl_and_validation() {
        let s: LwSnapshot = serde_json::from_str(r#"{"ambient":{"lux":"120.5"}}"#).unwrap();
        assert!(s.validate().is_ok());
        let t = Instant::now();
        let mut d = LwData::default();
        d.apply(&s, t, true);
        let at = |m: u64| t + Duration::from_secs(m * 60);
        assert_eq!(d.ambient_lux(at(9)), Some(120.5));
        assert_eq!(d.ambient_lux(at(11)), None);
        let bad = LwSnapshot {
            ambient: Some(Some(LwAmbient {
                lux: Some(f64::NAN),
            })),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn m4_blocks_ttl_and_validation() {
        let j = r#"{"air":{"indoor_pm25":"unknown","fan_pct":66},"energy":{"house_w":1247,"circuits":[{"key":"s1","label":"S1","w":542}]},
            "washer":{"state":"running","elapsed_s":410},"dryer":{"running":"on","since":"2026-01-01T12:00:00Z"},
            "house":{"leaks":[{"label":"W","wet":false}]},"calendar":{"events":[{"title":"x","start":"2026-01-02","end":"2026-01-03","all_day":true}]}}"#;
        let s: LwSnapshot = serde_json::from_str(j).unwrap();
        assert!(s.validate().is_ok());
        let t = Instant::now();
        let mut d = LwData::default();
        d.apply(&s, t, true);
        let at = |m: u64| t + Duration::from_secs(m * 60);
        assert!(d.air(at(29)).is_some() && d.air(at(31)).is_none());
        assert!(d.energy(at(4)).is_some() && d.energy(at(6)).is_none());
        assert!(d.washer(at(60)).is_some() && d.calendar(at(60)).is_some());
        assert_eq!(d.dryer(t).unwrap().running, Some(true));
        assert_eq!(d.air(t).unwrap().indoor_pm25, None);
        let bad = LwSnapshot {
            house: Some(Some(LwHouse {
                leaks: vec![LwLeak::default(); 9],
                ..Default::default()
            })),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
        let long = LwSnapshot {
            calendar: Some(Some(LwCalendar {
                events: vec![LwCalEvent {
                    title: "x".repeat(65),
                    start: "2026-01-02".into(),
                    end: "2026-01-02".into(),
                    all_day: true,
                }],
            })),
            ..Default::default()
        };
        assert!(long.validate().is_err());
    }

    #[test]
    fn ranges_clamped_and_bad_times_dropped() {
        let snap = |j: &str| serde_json::from_str::<LwSnapshot>(j).unwrap();
        // Only the initial length is rejected; numbers are clamped on apply.
        let w = snap(r#"{"house":{"windows":[{"label":"K","initial":"KIT","open":true}]}}"#);
        assert_eq!(w.validate().unwrap_err().field, "house.windows[0].initial");
        let s = snap(
            r#"{"air":{"fan_pct":101,"filter_pct":-1},
                "energy":{"house_w":-5,"ups":[{"name":"u","charge_pct":101,"load_pct":151}]},
                "washer":{"elapsed_s":-1}}"#,
        );
        s.validate().unwrap();
        let (t, mut d) = (Instant::now(), LwData::default());
        d.apply(&s, t, true);
        let (a, e) = (d.air(t).unwrap(), d.energy(t).unwrap());
        assert_eq!((a.fan_pct, a.filter_pct), (Some(100.0), Some(0.0)));
        assert_eq!(e.house_w, Some(0.0));
        assert_eq!(
            (e.ups[0].charge_pct, e.ups[0].load_pct),
            (Some(100.0), Some(150.0))
        );
        assert_eq!(d.washer(t).unwrap().elapsed_s, Some(0.0));
        let s = snap(r#"{"energy":{"house_w":1e9},"washer":{"elapsed_s":1e9}}"#);
        d.apply(&s, t, true);
        assert_eq!(d.energy(t).unwrap().house_w, Some(100_000.0));
        assert_eq!(d.washer(t).unwrap().elapsed_s, Some(172_800.0));
        // Unparsable times do not reject the push: they are dropped.
        let s = snap(
            r#"{"dryer":{"running":true,"since":"yesterday"},
                "house":{"garage":[{"label":"G","open":true,"since":"soon"}]},
                "calendar":{"events":[
                  {"title":"bad","start":"tomorrow","end":"2026-01-03"},
                  {"title":"good","start":"2026-01-02","end":"2026-01-03","all_day":true}]}}"#,
        );
        s.validate().unwrap();
        let (t, mut d) = (Instant::now(), LwData::default());
        d.apply(&s, t, true);
        assert_eq!(d.dryer(t).unwrap().since, None);
        assert_eq!(d.house(t).unwrap().garage[0].since, None);
        let ev = &d.calendar(t).unwrap().events;
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].title, "good");
    }
    #[test]
    fn ride_block_reads_unknown_as_null_expires_in_10_s_and_ignores_est() {
        let now = Instant::now();
        let snap: LwSnapshot = serde_json::from_str(
            r#"{"ride":{"active":"on","watts":"unknown","cadence_rpm":88,"speed_kph":9999,
                "distance_km":"unavailable","started":"not a time","est_ftp_w":300}}"#,
        )
        .unwrap();
        snap.validate().unwrap();
        let mut d = LwData::default();
        d.apply(&snap, now, true);
        let r = d.ride(now).unwrap();
        assert_eq!(
            (r.active, r.watts, r.cadence_rpm, r.speed_kph, r.distance_km),
            (Some(true), None, Some(88.0), Some(400.0), None)
        );
        assert!(r.started.is_none() && r.est_ftp_w.is_none());
        assert!(d.ride(now + Duration::from_secs(9)).is_some());
        assert!(d.ride(now + Duration::from_secs(11)).is_none());
        assert_eq!(d.ages(now).ride, Some(0));
        let bad = LwSnapshot {
            ride: Some(Some(LwRide {
                started: Some("x".repeat(65)),
                ..Default::default()
            })),
            ..Default::default()
        };
        assert_eq!(bad.validate().unwrap_err().field, "ride.started");
        d.apply(
            &LwSnapshot {
                ride: Some(None),
                ..Default::default()
            },
            now,
            false,
        );
        assert!(d.ride(now).is_none());
    }

    #[test]
    fn printer_and_vacuum_blocks_validate_clamp_and_clear() {
        let now = Instant::now();
        let long = "x".repeat(65);
        let bad = LwSnapshot {
            printer: Some(Some(LwPrinter {
                stage: Some(long.clone()),
                ..Default::default()
            })),
            ..Default::default()
        };
        assert_eq!(bad.validate().unwrap_err().field, "printer.stage");
        let bad = LwSnapshot {
            vacuum: Some(Some(LwVacuum {
                room: Some(long),
                ..Default::default()
            })),
            ..Default::default()
        };
        assert_eq!(bad.validate().unwrap_err().field, "vacuum.room");
        // Strings such as "unknown" read as null; out-of-range numbers are clamped.
        let snap: LwSnapshot = serde_json::from_str(
            r#"{"printer":{"state":"printing","progress_pct":180,"eta_s":"unknown","layer":-3,"nozzle_c":5000},
                "vacuum":{"state":"cleaning","battery_pct":140,"area_m2":"12.5","error":"unavailable"}}"#,
        )
        .unwrap();
        snap.validate().unwrap();
        let mut d = LwData::default();
        d.apply(&snap, now, true);
        let p = d.printer(now).unwrap();
        assert_eq!(
            (p.progress_pct, p.eta_s, p.layer, p.nozzle_c),
            (Some(100.0), None, Some(0.0), Some(999.0))
        );
        let v = d.vacuum(now).unwrap();
        assert_eq!(
            (v.battery_pct, v.area_m2, v.error.clone()),
            (Some(100.0), Some(12.5), None)
        );
        // PATCH null clears one block and keeps the other; PUT without it clears too.
        let clear = LwSnapshot {
            printer: Some(None),
            ..Default::default()
        };
        d.apply(&clear, now, false);
        assert!(d.printer(now).is_none() && d.vacuum(now).is_some());
        d.apply(&LwSnapshot::default(), now, true);
        assert!(d.vacuum(now).is_none());
        // 24 h TTL.
        d.apply(&snap, now, true);
        let late = now + Duration::from_secs(24 * 3600 + 1);
        assert!(d.printer(late).is_none() && d.vacuum(late).is_none());
        assert_eq!(d.ages(now).printer, Some(0));
    }
}
