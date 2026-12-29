//! Settings models and validation.

use crate::curve::OutputCurve;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

/// A validation failure naming the offending field.
#[derive(Debug, Clone, PartialEq, Error, Serialize, Deserialize, ToSchema)]
#[error("{field}: {message}")]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: &str, message: &str) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }

    fn under(mut self, prefix: &str) -> Self {
        self.field = if self.field.is_empty() {
            prefix.into()
        } else {
            format!("{prefix}.{}", self.field)
        };
        self
    }
}

pub trait Validate {
    fn validate(&self) -> Result<(), FieldError>;
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Validate for Rgb {
    fn validate(&self) -> Result<(), FieldError> {
        Ok(())
    }
}

pub const MAX_TEXT_CHARS: usize = 200;

/// Serialized `type` tags of `Content`, in declaration order (checked by a unit test).
pub const CONTENT_TYPES: [&str; 6] = ["blank", "solid", "text", "test_pattern", "page", "playlist"];
/// Serialized names of `StripEffect`, in declaration order (checked by a unit test).
pub const STRIP_EFFECTS: [&str; 5] = ["solid", "rainbow", "breathe", "scene", "motion"];

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Content {
    Blank,
    Solid { color: Rgb },
    Text { text: String, color: Rgb },
    TestPattern,
    Page { id: String },
    Playlist { id: String },
}

impl Validate for Content {
    fn validate(&self) -> Result<(), FieldError> {
        if let Content::Page { id } | Content::Playlist { id } = self {
            let ok = (1..=32).contains(&id.len())
                && id.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                });
            if !ok {
                return Err(FieldError::new("id", "must match [a-z0-9_-]{1,32}"));
            }
        }
        if let Content::Text { text, .. } = self {
            if text.chars().count() > MAX_TEXT_CHARS {
                return Err(FieldError::new("text", "at most 200 characters"));
            }
            if text.chars().any(char::is_control) {
                return Err(FieldError::new("text", "control characters not allowed"));
            }
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
// Keep `PanelUpdate` in sync when adding fields here.
pub struct PanelSettings {
    pub on: bool,
    /// 1-100, relative to brightness_cap
    pub brightness: u8,
    /// 1-100 % of hardware maximum; full-white content above 50 can exceed the J1 rating unless the power limiter scales it
    #[serde(default = "default_cap")]
    pub brightness_cap: u8,
    /// Per-channel gain, 0.0-1.0
    pub white_balance: [f32; 3],
    /// Output curve applied to pixel values, with 11-bit precision
    pub output_curve: OutputCurve,
    /// Exponent for the `gamma` curve, 1.0-3.0
    #[serde(default = "default_gamma")]
    pub gamma: f32,
    pub content: Content,
}

fn default_gamma() -> f32 {
    2.2
}

fn default_cap() -> u8 {
    50
}

impl PanelSettings {
    /// Hardware brightness: `brightness` scaled by the cap, at least 1.
    pub fn hw_brightness(&self) -> u8 {
        (u16::from(self.brightness) * u16::from(self.brightness_cap) / 100).max(1) as u8
    }

    /// As `hw_brightness`, unrounded (percent, at least 1).
    pub fn hw_brightness_f(&self) -> f32 {
        (f32::from(self.brightness) * f32::from(self.brightness_cap) / 100.0).max(1.0)
    }
}

/// `PUT /panel` body: like `PanelSettings`, but an absent `brightness_cap` keeps the current one.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct PanelUpdate {
    pub on: bool,
    /// 1-100, relative to brightness_cap
    pub brightness: u8,
    /// Absent keeps the current cap; null resets it. 1-100 % of hardware maximum.
    pub brightness_cap: Option<u8>,
    /// Per-channel gain, 0.0-1.0
    pub white_balance: [f32; 3],
    /// Absent keeps the current curve; null resets it.
    pub output_curve: Option<OutputCurve>,
    /// Absent keeps the current gamma; null resets it. 1.0-3.0.
    pub gamma: Option<f32>,
    pub content: Content,
}

impl Default for PanelUpdate {
    fn default() -> Self {
        let p = PanelSettings::default();
        Self {
            on: p.on,
            brightness: p.brightness,
            brightness_cap: None,
            white_balance: p.white_balance,
            output_curve: None,
            gamma: None,
            content: p.content,
        }
    }
}

impl PanelUpdate {
    pub fn into_settings(self, current: &PanelSettings) -> PanelSettings {
        PanelSettings {
            on: self.on,
            brightness: self.brightness,
            brightness_cap: self.brightness_cap.unwrap_or(current.brightness_cap),
            white_balance: self.white_balance,
            output_curve: self.output_curve.unwrap_or(current.output_curve),
            gamma: self.gamma.unwrap_or(current.gamma),
            content: self.content,
        }
    }
}

impl Default for PanelSettings {
    fn default() -> Self {
        Self {
            on: true,
            brightness: 100,
            brightness_cap: default_cap(),
            white_balance: [1.0, 1.0, 1.0],
            output_curve: OutputCurve::default(),
            gamma: default_gamma(),
            content: Content::Blank,
        }
    }
}

impl Validate for PanelSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if !(1..=100).contains(&self.brightness) {
            return Err(FieldError::new("brightness", "must be 1-100"));
        }
        if !(1..=100).contains(&self.brightness_cap) {
            return Err(FieldError::new("brightness_cap", "must be 1-100"));
        }
        if self
            .white_balance
            .iter()
            .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
        {
            return Err(FieldError::new(
                "white_balance",
                "each channel must be 0.0-1.0",
            ));
        }
        if !(1.0..=3.0).contains(&self.gamma) {
            return Err(FieldError::new("gamma", "must be 1.0-3.0"));
        }
        self.content.validate().map_err(|e| e.under("content"))
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum StripEffect {
    Solid,
    Rainbow,
    Breathe,
    /// Follows the display: Living Window scenes drive it, any other content is sampled from
    /// the bottom of the panel. Dark while the panel is off.
    Scene,
    /// Like `scene`, but the bar also moves with the picture and the weather. Works with or
    /// without Living Window.
    Motion,
}

/// Which band of the panel the `scene` strip samples.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum SampleRegion {
    /// The scene's own band in Living Window; the bottom 8 rows elsewhere.
    #[default]
    Auto,
    Bottom,
    LowerThird,
    Full,
}

/// How a zone's pixels collapse to one colour.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum SampleMethod {
    Mean,
    /// Saturated pixels dominate (default).
    #[default]
    Vivid,
    /// Mean of the most common colour.
    Dominant,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct StripSettings {
    pub on: bool,
    /// 1-255
    pub brightness: u8,
    pub color: Rgb,
    pub effect: StripEffect,
    /// Sampling band for effect `scene`.
    pub sample_region: SampleRegion,
    pub sample_method: SampleMethod,
    /// Chroma scale, 0.0-2.0.
    pub saturation: f32,
    /// Smoothing time constant in ms, 0-2000 (0 = off).
    pub smoothing_ms: u32,
    /// Strength of the movement in effect `motion`, 0-100 (0 = colour only).
    pub motion_intensity: u8,
}

impl Default for StripSettings {
    fn default() -> Self {
        Self {
            on: false,
            brightness: 128,
            color: Rgb {
                r: 255,
                g: 255,
                b: 255,
            },
            effect: StripEffect::Solid,
            sample_region: SampleRegion::Auto,
            sample_method: SampleMethod::Vivid,
            saturation: 1.0,
            smoothing_ms: 200,
            motion_intensity: 75,
        }
    }
}

impl Validate for StripSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if self.brightness == 0 {
            return Err(FieldError::new("brightness", "must be 1-255"));
        }
        if !(0.0..=2.0).contains(&self.saturation) {
            return Err(FieldError::new("saturation", "must be 0.0-2.0"));
        }
        if self.smoothing_ms > 2000 {
            return Err(FieldError::new("smoothing_ms", "must be 0-2000"));
        }
        if self.motion_intensity > 100 {
            return Err(FieldError::new("motion_intensity", "must be 0-100"));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum FanMode {
    Auto,
    /// `percent` is 0-100; the store rounds it to the nearest 10.
    Manual {
        percent: u8,
    },
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub struct CurvePoint {
    pub temp_c: f32,
    pub percent: u8,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct FanSettings {
    pub mode: FanMode,
    /// 2-8 points, temperatures strictly increasing.
    pub curve: Vec<CurvePoint>,
    /// Auto mode only: the speed falls only once the curve at this many degrees above the
    /// current temperature is lower; rises are immediate. 0 to 10 degC, 0 turns it off.
    pub hysteresis_c: f32,
}

impl FanSettings {
    fn default_curve() -> Vec<CurvePoint> {
        vec![
            CurvePoint {
                temp_c: 40.0,
                percent: 30,
            },
            CurvePoint {
                temp_c: 55.0,
                percent: 50,
            },
            CurvePoint {
                temp_c: 70.0,
                percent: 100,
            },
        ]
    }

    /// Round a manual percent to the nearest 10.
    pub(crate) fn normalize(&mut self) {
        if let FanMode::Manual { percent } = &mut self.mode {
            *percent = ((u16::from(*percent) + 5) / 10 * 10) as u8;
        }
    }
}

impl Default for FanSettings {
    fn default() -> Self {
        Self {
            mode: FanMode::Auto,
            curve: Self::default_curve(),
            hysteresis_c: 2.0,
        }
    }
}

impl Validate for FanSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if let FanMode::Manual { percent } = self.mode {
            if percent > 100 {
                return Err(FieldError::new("mode.percent", "must be 0-100"));
            }
        }
        if !self.hysteresis_c.is_finite() || !(0.0..=10.0).contains(&self.hysteresis_c) {
            return Err(FieldError::new("hysteresis_c", "must be between 0 and 10"));
        }
        if !(2..=8).contains(&self.curve.len()) {
            return Err(FieldError::new("curve", "must have 2-8 points"));
        }
        if self
            .curve
            .iter()
            .any(|p| !p.temp_c.is_finite() || p.percent > 100)
        {
            return Err(FieldError::new(
                "curve",
                "temp must be finite, percent 0-100",
            ));
        }
        if self.curve.windows(2).any(|w| w[1].temp_c <= w[0].temp_c) {
            return Err(FieldError::new(
                "curve",
                "temperatures must strictly increase",
            ));
        }
        Ok(())
    }
}

/// One calibration point: per-panel current at full white for a brightness.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub struct PanelCurvePoint {
    /// Panel brightness, 0..=100.
    pub brightness_pct: f32,
    /// Current of one panel showing full white at that brightness (A).
    pub amps: f32,
}

/// Per-panel current at full white (linear mode), derived from whole-board readings with ~10 % margin; see docs/hardware.md.
pub fn default_panel_curve() -> Vec<PanelCurvePoint> {
    [
        (0.0, 0.1),
        (25.0, 0.5),
        (50.0, 0.85),
        (68.0, 1.15),
        (85.0, 1.4),
        (100.0, 1.7),
    ]
    .map(|(brightness_pct, amps)| PanelCurvePoint {
        brightness_pct,
        amps,
    })
    .to_vec()
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct PowerSettings {
    /// Per-panel full-white current by brightness; 2-16 points, brightness and amps rising.
    pub panel_curve: Vec<PanelCurvePoint>,
    pub strip_ma_per_led: f32,
    pub j1_budget_a: f32,
    pub pi_reserve_a: f32,
    pub lead_budget_a: f32,
    /// When false the engine does not dim to stay within the budgets.
    pub limiter_enabled: bool,
    /// Re-send panel chip config every reinit interval; off keeps only the re-send after a supply dip.
    pub panel_reinit: bool,
}

impl Default for PowerSettings {
    fn default() -> Self {
        Self {
            panel_curve: default_panel_curve(),
            strip_ma_per_led: 60.0,
            j1_budget_a: 7.0,
            pi_reserve_a: 1.5,
            lead_budget_a: 3.8,
            limiter_enabled: true,
            panel_reinit: true,
        }
    }
}

impl Validate for PowerSettings {
    fn validate(&self) -> Result<(), FieldError> {
        let fields = [
            (
                "strip_ma_per_led",
                "Strip current per LED",
                self.strip_ma_per_led,
            ),
            ("j1_budget_a", "J1 budget", self.j1_budget_a),
            ("pi_reserve_a", "Pi reserve", self.pi_reserve_a),
            ("lead_budget_a", "Lead budget", self.lead_budget_a),
        ];
        for (name, label, v) in fields {
            if !v.is_finite() || v < 0.0 {
                return Err(FieldError::new(
                    name,
                    &format!("{label} must be a number, 0 or more"),
                ));
            }
        }
        let c = &self.panel_curve;
        if !(2..=16).contains(&c.len()) {
            return Err(FieldError::new("panel_curve", "needs 2 to 16 points"));
        }
        for p in c {
            if !p.brightness_pct.is_finite() || !(0.0..=100.0).contains(&p.brightness_pct) {
                return Err(FieldError::new(
                    "panel_curve",
                    "brightness must be between 0 and 100",
                ));
            }
            if !p.amps.is_finite() || p.amps < 0.0 {
                return Err(FieldError::new("panel_curve", "amps must be 0 or more"));
            }
        }
        if c[0].brightness_pct != 0.0 || c[c.len() - 1].brightness_pct != 100.0 {
            return Err(FieldError::new(
                "panel_curve",
                "must start at brightness 0 and end at 100",
            ));
        }
        if c[c.len() - 1].amps <= 0.0 {
            return Err(FieldError::new(
                "panel_curve",
                "amps at brightness 100 must be above 0",
            ));
        }
        for w in c.windows(2) {
            if w[1].brightness_pct <= w[0].brightness_pct {
                return Err(FieldError::new(
                    "panel_curve",
                    "brightness must be sorted with no repeats",
                ));
            }
            if w[1].amps < w[0].amps {
                return Err(FieldError::new(
                    "panel_curve",
                    "amps must not decrease as brightness rises",
                ));
            }
        }
        if self.lead_budget_a <= 0.0 {
            return Err(FieldError::new(
                "lead_budget_a",
                "Lead budget must be above 0",
            ));
        }
        if self.j1_budget_a - self.pi_reserve_a <= 0.0 {
            return Err(FieldError::new(
                "pi_reserve_a",
                "Pi reserve must be less than the J1 budget",
            ));
        }
        Ok(())
    }
}

/// Nightly (03:xx) update check and install. Off: releases are looked up only when asked for.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct UpdateSettings {
    pub auto: bool,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self { auto: true }
    }
}

/// When a changed `stats` value is worth an event. Each field is gated on its own: it is
/// updated in the event once it differs by at least its delta from the value last published
/// (hysteresis), so an event never carries jitter below a field's delta. After `heartbeat_s` an
/// event goes out with the previously published values and the current uptime; the heartbeat does
/// not refresh gated fields, since a drift under the delta is within tolerance by definition.
/// Uptime alone never publishes. `/state` always serves the latest sample.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct StatsReporting {
    /// SoC temperature step in deg C, 0.1 to 10.
    pub temp_c_delta: f32,
    /// 1-minute load average step, 0.01 to 5.
    pub load_delta: f32,
    /// Memory used step in percentage points, 0.1 to 20.
    pub mem_pct_delta: f32,
    /// Disk used step in percentage points, 0.001 to 5.
    pub disk_pct_delta: f32,
    /// Seconds after which stats publish even if nothing moved, 30 to 3600. Refreshes uptime only; gated fields keep their published values.
    pub heartbeat_s: u32,
}

impl Default for StatsReporting {
    fn default() -> Self {
        Self {
            temp_c_delta: 1.0,
            load_delta: 0.25,
            mem_pct_delta: 0.5,
            disk_pct_delta: 0.01,
            heartbeat_s: 300,
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct FanReporting {
    /// Seconds of tach pulses averaged for the reported RPM, and the minimum gap between
    /// events that differ only in RPM. Fault detection does not depend on it. 2 to 60.
    pub rpm_window_s: u32,
}

impl Default for FanReporting {
    fn default() -> Self {
        Self { rpm_window_s: 10 }
    }
}

/// How often live readings are reported (events, Home Assistant).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug, Default)]
#[serde(default)]
pub struct TelemetrySettings {
    pub stats: StatsReporting,
    pub fans: FanReporting,
}

impl Validate for TelemetrySettings {
    fn validate(&self) -> Result<(), FieldError> {
        let st = &self.stats;
        let ranges = [
            ("stats.temp_c_delta", st.temp_c_delta, 0.1, 10.0),
            ("stats.load_delta", st.load_delta, 0.01, 5.0),
            ("stats.mem_pct_delta", st.mem_pct_delta, 0.1, 20.0),
            ("stats.disk_pct_delta", st.disk_pct_delta, 0.001, 5.0),
        ];
        for (name, v, lo, hi) in ranges {
            if !v.is_finite() || !(lo..=hi).contains(&v) {
                return Err(FieldError::new(
                    name,
                    &format!("must be between {lo} and {hi}"),
                ));
            }
        }
        if !(30..=3600).contains(&st.heartbeat_s) {
            return Err(FieldError::new(
                "stats.heartbeat_s",
                "must be between 30 and 3600",
            ));
        }
        if !(2..=60).contains(&self.fans.rpm_window_s) {
            return Err(FieldError::new(
                "fans.rpm_window_s",
                "must be between 2 and 60",
            ));
        }
        Ok(())
    }
}

/// Network access to the unit's own API.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug, Default)]
#[serde(default)]
pub struct NetworkSettings {
    /// Extra DNS names the unit answers to in the `Host` header (for example behind a reverse
    /// proxy), at most 16, lowercase. The unit's own name, `.local` names, its IP addresses and
    /// `<name>.<search domain>` are always allowed.
    pub allowed_hosts: Vec<String>,
}

impl NetworkSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Validate for NetworkSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if self.allowed_hosts.len() > 16 {
            return Err(FieldError::new("allowed_hosts", "at most 16 names"));
        }
        let bad = |h: &String| {
            h.parse::<std::net::IpAddr>().is_ok() || !valid_host(h) || *h != h.to_ascii_lowercase()
        };
        if self.allowed_hosts.iter().any(bad) {
            return Err(FieldError::new(
                "allowed_hosts",
                "must be lowercase DNS names (no IP addresses, ports or paths)",
            ));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct Settings {
    pub panel: PanelSettings,
    pub strip: StripSettings,
    pub fans: [FanSettings; 2],
    pub power: PowerSettings,
    pub update: UpdateSettings,
    pub telemetry: TelemetrySettings,
    #[serde(skip_serializing_if = "NetworkSettings::is_default")]
    pub network: NetworkSettings,
    #[serde(skip_serializing_if = "LwSettings::is_default")]
    pub living_window: LwSettings,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
pub struct LwSite {
    /// -90..90
    pub lat: f64,
    /// -180..180
    pub lon: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LwColon {
    Steady,
    Blink,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwClock {
    pub h12: bool,
    pub seconds: bool,
    pub lead0: bool,
    pub colon: LwColon,
}

impl Default for LwClock {
    fn default() -> Self {
        Self {
            h12: true,
            seconds: false,
            lead0: false,
            colon: LwColon::Steady,
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwNight {
    /// Night mode on (default). Off: the night window never applies (`night_force` still does).
    /// Omitted from settings.json while on.
    #[serde(skip_serializing_if = "is_true")]
    pub enabled: bool,
    /// "HH:MM", local time.
    pub start: String,
    /// "HH:MM", local time.
    pub end: String,
    /// 1-100
    pub brightness_pct: u8,
}

impl Default for LwNight {
    fn default() -> Self {
        Self {
            enabled: true,
            start: "21:30".into(),
            end: "07:00".into(),
            brightness_pct: 15,
        }
    }
}

fn valid_hhmm(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b[..2].iter().chain(&b[3..]).all(u8::is_ascii_digit)
        && s[..2].parse::<u8>().is_ok_and(|h| h < 24)
        && s[3..].parse::<u8>().is_ok_and(|m| m < 60)
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwTempUnit {
    /// Follow the unit system Home Assistant pushes (`units.temp`); Celsius until it does.
    #[default]
    Auto,
    C,
    F,
}

impl LwTempUnit {
    /// `auto` takes the pushed unit (never `auto` itself), falling back to Celsius.
    pub fn resolve(self, pushed: Option<LwTempUnit>) -> LwTempUnit {
        match self {
            LwTempUnit::Auto => pushed
                .filter(|u| *u != LwTempUnit::Auto)
                .unwrap_or(LwTempUnit::C),
            u => u,
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwSettings {
    pub enabled: bool,
    pub site: Option<LwSite>,
    pub clock: LwClock,
    pub night: LwNight,
    pub temp_unit: LwTempUnit,
    pub time: LwTime,
    /// Which world the weather scene shows. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwRotation::is_default")]
    pub rotation: LwRotation,
    /// Perceptual floor (OKLab L) for dark pixels. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwFloor::is_default")]
    pub floor: LwFloor,
    /// Typical dryer run in minutes (1-600, default 60). Omitted from settings.json while default.
    #[serde(skip_serializing_if = "is_default_dryer_min")]
    pub dryer_typical_min: u32,
    /// Home loop scenes in order, with on/off and seconds each. Omitted from settings.json while default.
    #[serde(
        skip_serializing_if = "is_default_home_loop",
        deserialize_with = "de_home_loop"
    )]
    pub home_loop: Vec<LwHomeScene>,
    /// What the Gallery scene shows, one row per turn. Empty means one Mosaic row. Omitted from
    /// settings.json while default.
    #[serde(
        skip_serializing_if = "is_default_gallery_order",
        deserialize_with = "de_gallery_order"
    )]
    pub gallery_order: Vec<LwGalleryRow>,
    /// Mosaic group the Gallery scene joins as a display. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwMosaic::is_default")]
    pub mosaic: LwMosaic,
    /// Gallery treatment. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwGallery::is_default")]
    pub gallery: LwGallery,
    /// Image fetch policy. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwImages::is_default")]
    pub images: LwImages,
    /// Ride scene settings. Omitted from settings.json while default.
    #[serde(skip_serializing_if = "LwRideSettings::is_default")]
    pub ride: LwRideSettings,
}

/// Ride scene settings.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct LwRideSettings {
    /// Functional threshold power in watts (50-1000, default 200). Power zones are fractions of it.
    pub ftp_w: u32,
}

/// Default functional threshold power, watts.
pub const RIDE_FTP_W: u32 = 200;

impl Default for LwRideSettings {
    fn default() -> Self {
        Self { ftp_w: RIDE_FTP_W }
    }
}

impl LwRideSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Validate for LwRideSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if !(50..=1000).contains(&self.ftp_w) {
            return Err(FieldError::new("ftp_w", "must be 50 to 1000"));
        }
        Ok(())
    }
}

/// Mosaic display client. The unit connects only while Living Window is enabled and `base_url`,
/// `group_id` and `api_key` are all set.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq)]
#[serde(default)]
pub struct LwMosaic {
    /// `http(s)://host[:port]` of the Mosaic server; empty = off.
    pub base_url: String,
    pub group_id: String,
    /// Stable display name in the group (`A-Za-z0-9_-`, 1-64).
    pub endpoint_id: String,
    /// Write-only. Never returned: see `has_api_key`. Empty or absent on a PUT keeps the stored key.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub api_key: String,
    /// Read-only: whether a key is stored (ignored on a PUT).
    #[serde(skip_serializing_if = "is_false")]
    pub has_api_key: bool,
    /// Write-only: forget the stored key.
    #[serde(skip_serializing_if = "is_false")]
    pub clear_api_key: bool,
}

fn is_true(v: &bool) -> bool {
    *v
}

fn is_false(v: &bool) -> bool {
    !*v
}

impl Default for LwMosaic {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            group_id: String::new(),
            endpoint_id: "pi-matrix".into(),
            api_key: String::new(),
            has_api_key: false,
            clear_api_key: false,
        }
    }
}

impl std::fmt::Debug for LwMosaic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LwMosaic")
            .field("base_url", &self.base_url)
            .field("group_id", &self.group_id)
            .field("endpoint_id", &self.endpoint_id)
            .field(
                "api_key",
                &if self.api_key.is_empty() { "" } else { "<set>" },
            )
            .finish()
    }
}

impl LwMosaic {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Whether the client should run (given Living Window is enabled).
    pub fn configured(&self) -> bool {
        !self.base_url.is_empty() && !self.group_id.is_empty() && !self.api_key.is_empty()
    }

    /// The API view: the key is replaced by `has_api_key`.
    pub fn redacted(&self) -> Self {
        Self {
            api_key: String::new(),
            has_api_key: !self.api_key.is_empty(),
            clear_api_key: false,
            ..self.clone()
        }
    }

    /// The stored value after a PUT of `self`: an empty key keeps `old`'s.
    pub fn merged(mut self, old: &LwMosaic) -> Self {
        if self.clear_api_key {
            self.api_key.clear();
        } else if self.api_key.is_empty() {
            self.api_key = old.api_key.clone();
        }
        self.has_api_key = false;
        self.clear_api_key = false;
        self
    }

    fn validate(&self) -> Result<(), FieldError> {
        if !self.base_url.is_empty() {
            let rest = self
                .base_url
                .strip_prefix("https://")
                .or_else(|| self.base_url.strip_prefix("http://"))
                .ok_or_else(|| {
                    FieldError::new("base_url", "must start with http:// or https://")
                })?;
            let ok = !rest.is_empty()
                && self.base_url.len() <= 200
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b));
            if !ok {
                return Err(FieldError::new(
                    "base_url",
                    "must be http(s)://host[:port] with no path",
                ));
            }
        }
        let id = |s: &str| {
            (1..=64).contains(&s.len())
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        };
        if !self.group_id.is_empty() && !id(&self.group_id) {
            return Err(FieldError::new("group_id", "1-64 of A-Z a-z 0-9 _ -"));
        }
        if !id(&self.endpoint_id) {
            return Err(FieldError::new("endpoint_id", "1-64 of A-Z a-z 0-9 _ -"));
        }
        if self.api_key.len() > 256 || !self.api_key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(FieldError::new("api_key", "up to 256 printable characters"));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwPalette {
    /// The shared 32-colour palette.
    Fixed,
    /// A palette of 24 colours taken from each photo (keeps hues that the shared palette shifts).
    #[default]
    Adaptive,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwDither {
    #[default]
    Bayer,
    /// Floyd-Steinberg error diffusion.
    #[serde(rename = "floyd_steinberg", alias = "fs")]
    Fs,
    /// Nearest colour, no dither.
    None,
    /// Ordered dither from a precomputed 64x64 blue-noise texture.
    BlueNoise,
}

/// How the Gallery turns a photo into pixels.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwStyle {
    /// A palette and dither (the look so far).
    #[default]
    PixelArt,
    /// Linear-light downscale, full 8-bit colour and a display-adaptive tone curve.
    Faithful,
}

/// Pixel-art downscale.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwDownscale {
    /// Box average.
    #[default]
    Area,
    /// Keeps thin high-contrast features that a box average washes out.
    Feature,
}

/// Faithful tone curve.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwToneMap {
    #[default]
    MantiukSimple,
    Reinhard,
    Aces,
    Hable,
}

/// What the Gallery does with a landscape photo.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwLandscape {
    /// Centre crop to 2:1.
    #[default]
    Crop,
    /// Show the whole photo, bars filled per `bar_fill`.
    Fit,
}

/// How the bars around a fitted photo are filled.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwBarFill {
    /// Blurred, darkened copy of the photo.
    #[default]
    Blur,
    /// Dominant colour, darkened.
    SolidDominant,
    Black,
}

/// Where a crop window sits vertically.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwFocus {
    /// Portraits: most detail, biased to the upper third. Landscapes: centre.
    #[default]
    Auto,
    Center,
    Top,
    UpperThird,
}

/// Width over height of the `crop_fit` crop. Reads the old numeric values (nearest choice).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(try_from = "CropAspectIn")]
pub enum LwCropAspect {
    #[default]
    #[serde(rename = "1:1")]
    #[schema(rename = "1:1")]
    Square,
    #[serde(rename = "4:5")]
    #[schema(rename = "4:5")]
    FourFive,
    #[serde(rename = "3:4")]
    #[schema(rename = "3:4")]
    ThreeFour,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CropAspectIn {
    Name(String),
    Num(f64),
}

impl TryFrom<CropAspectIn> for LwCropAspect {
    type Error = String;
    fn try_from(v: CropAspectIn) -> Result<Self, String> {
        match v {
            CropAspectIn::Name(s) => match s.as_str() {
                "1:1" => Ok(Self::Square),
                "4:5" => Ok(Self::FourFive),
                "3:4" => Ok(Self::ThreeFour),
                _ => Err("must be 1:1, 4:5 or 3:4".into()),
            },
            CropAspectIn::Num(n) if n.is_finite() => {
                let d = |a: f64| (a - n).abs();
                let all = [Self::Square, Self::FourFive, Self::ThreeFour];
                Ok(all
                    .into_iter()
                    .min_by(|a, b| d(a.ratio()).total_cmp(&d(b.ratio())))
                    .unwrap_or_default())
            }
            CropAspectIn::Num(_) => Err("must be 1:1, 4:5 or 3:4".into()),
        }
    }
}

impl LwCropAspect {
    /// Width over height.
    pub fn ratio(self) -> f64 {
        match self {
            Self::Square => 1.0,
            Self::FourFive => 0.8,
            Self::ThreeFour => 0.75,
        }
    }
}

/// Whether the Gallery photo drifts.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwMotion {
    /// A still, centred window.
    #[default]
    Off,
    KenBurns,
    /// Drift only while Mosaic's own settings have Ken Burns on.
    FollowMosaic,
}

/// What the Gallery does with a portrait photo (aspect below 1.2).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwPortrait {
    /// Crop to `portrait_crop_aspect`, show it crisp and centred over a blurred, dimmed copy.
    #[default]
    CropFit,
    /// Keep the previous landscape photo.
    Skip,
    /// Pillarbox the whole photo.
    Fit,
    /// Crop a 2:1 band.
    Crop,
}

/// Gallery treatment (captions are never drawn).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct LwGallery {
    pub palette: LwPalette,
    pub dither: LwDither,
    /// What to do with portrait photos.
    pub portrait: LwPortrait,
    /// Width over height of the `crop_fit` crop.
    pub portrait_crop_aspect: LwCropAspect,
    /// Landscape photos: centre crop to 2:1, or fit whole.
    pub landscape: LwLandscape,
    /// Photos wider than this (width over height) are landscape (1.0-2.0, default 1.2).
    pub landscape_threshold: f64,
    /// Fill of the bars around a fitted photo.
    pub bar_fill: LwBarFill,
    /// How much the bar fill is darkened (0-80 %, default 40).
    pub bar_darken: u8,
    /// Vertical crop focus.
    pub focus: LwFocus,
    /// Dither strength (0-1, default 1).
    pub dither_strength: f64,
    /// Minimum seconds a photo stays up; a sooner Mosaic switch keeps it (0-3600, 0 = synced).
    pub min_hold_s: u32,
    /// Photo drift.
    pub motion: LwMotion,
    /// Drift speed (0.25-4, default 1).
    pub motion_speed: f64,
    /// Stretch each photo's contrast (1st to 99th percentile of lightness, gain at most 3x).
    pub auto_levels: bool,
    /// Shadow-lift exponent (0.4-1.0, default 0.85; lower lifts shadows more).
    pub shadow_gamma: f64,
    /// Lightness floor by day (OKLab L, 0-0.6, default 0.40).
    pub floor_day: f64,
    /// Lightness floor by night (OKLab L, 0-0.6, default 0.20).
    pub floor_night: f64,
    /// OKLab lightness offset (-0.2 to 0.2, default 0).
    pub brightness: f64,
    /// Contrast around mid lightness (0.5-1.5, default 1).
    pub contrast: f64,
    /// Chroma scale on top of the tone curve (0-2, default 1).
    pub saturation: f64,
    /// Blue to yellow shift (-1 to 1, default 0).
    pub warmth: f64,
    /// Green to magenta shift (-1 to 1, default 0).
    pub tint: f64,
    /// Unsharp mask before quantising (0-1, default 0.3).
    pub sharpen: f64,
    /// Adaptive palette size (8-64, default 24); the fixed palette ignores it.
    pub colors: u8,
    /// How much of the auto-contrast stretch is applied (0-1, default 1).
    pub auto_levels_strength: f64,
    /// Soft knee on the brightest tones (0-1, default 0).
    pub highlight_rolloff: f64,
    /// Pixel art (palette, dither) or faithful (full colour, display-adaptive tone curve).
    pub style: LwStyle,
    /// Pixel art downscale (area or feature-preserving).
    pub downscale: LwDownscale,
    /// Faithful: tone curve.
    pub tone_map: LwToneMap,
    /// Faithful: effective black of the panel behind its diffuser (OKLab L, 0-0.4, default 0.12).
    pub display_black_l: f64,
    /// Faithful: ambient light reflected off the diffuser (0-0.3, default 0.05).
    pub reflectance: f64,
    /// Faithful: relative peak luminance (0.3-1, default 1).
    pub peak: f64,
    /// Named set of the tone, palette and dither fields (see `LW_LOOK_FIELDS`). Choosing one
    /// writes its fields; any other value of a covered field makes this `custom`.
    pub look: LwLook,
}

impl Default for LwGallery {
    fn default() -> Self {
        Self {
            palette: LwPalette::default(),
            dither: LwDither::default(),
            portrait: LwPortrait::default(),
            portrait_crop_aspect: LwCropAspect::default(),
            landscape: LwLandscape::default(),
            landscape_threshold: 1.2,
            bar_fill: LwBarFill::default(),
            bar_darken: 40,
            focus: LwFocus::default(),
            dither_strength: 1.0,
            min_hold_s: 0,
            motion: LwMotion::default(),
            motion_speed: 1.0,
            auto_levels: true,
            shadow_gamma: 0.85,
            floor_day: 0.40,
            floor_night: 0.20,
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            warmth: 0.0,
            tint: 0.0,
            sharpen: 0.3,
            colors: 24,
            auto_levels_strength: 1.0,
            highlight_rolloff: 0.0,
            style: LwStyle::default(),
            downscale: LwDownscale::default(),
            tone_map: LwToneMap::default(),
            display_black_l: 0.12,
            reflectance: 0.05,
            peak: 1.0,
            look: LwLook::PixelArt,
        }
    }
}

/// Photo look presets, owned by the unit.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwLook {
    /// Faithful colour with a filmic tone curve.
    Natural,
    /// The pixel-art look with extra saturation.
    Vivid,
    /// Palette and dither (the default look).
    #[default]
    PixelArt,
    /// Any other combination of the covered fields.
    Custom,
}

pub const LW_LOOKS: [LwLook; 4] = [
    LwLook::Natural,
    LwLook::Vivid,
    LwLook::PixelArt,
    LwLook::Custom,
];

/// The gallery fields a look preset covers.
pub const LW_LOOK_FIELDS: [&str; 21] = [
    "style",
    "downscale",
    "tone_map",
    "palette",
    "dither",
    "dither_strength",
    "colors",
    "auto_levels",
    "auto_levels_strength",
    "shadow_gamma",
    "floor_day",
    "floor_night",
    "brightness",
    "contrast",
    "saturation",
    "warmth",
    "tint",
    "sharpen",
    "highlight_rolloff",
    "display_black_l",
    "reflectance",
];

impl LwLook {
    pub fn id(self) -> &'static str {
        match self {
            Self::Natural => "natural",
            Self::Vivid => "vivid",
            Self::PixelArt => "pixel_art",
            Self::Custom => "custom",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Natural => "Natural",
            Self::Vivid => "Vivid",
            Self::PixelArt => "Pixel art",
            Self::Custom => "Custom",
        }
    }

    /// The preset as a gallery (only the covered fields differ from default); `None` for `custom`.
    pub fn tone(self) -> Option<LwGallery> {
        let d = LwGallery::default();
        match self {
            Self::PixelArt => Some(d),
            Self::Vivid => Some(LwGallery {
                saturation: 1.3,
                look: self,
                ..d
            }),
            Self::Natural => Some(LwGallery {
                style: LwStyle::Faithful,
                tone_map: LwToneMap::Hable,
                sharpen: 0.2,
                highlight_rolloff: 0.2,
                auto_levels_strength: 0.6,
                look: self,
                ..d
            }),
            Self::Custom => None,
        }
    }

    /// The preset's covered fields as JSON; `None` for `custom`.
    pub fn fields(self) -> Option<serde_json::Value> {
        let mut v = serde_json::to_value(self.tone()?).ok()?;
        v.as_object_mut()?
            .retain(|k, _| LW_LOOK_FIELDS.contains(&k.as_str()));
        Some(v)
    }
}

impl LwGallery {
    /// Whether every field a look covers equals `o`'s.
    fn same_tone(&self, o: &LwGallery) -> bool {
        let f = |g: &LwGallery| {
            let mut v = serde_json::to_value(g).unwrap_or_default();
            if let Some(m) = v.as_object_mut() {
                m.retain(|k, _| LW_LOOK_FIELDS.contains(&k.as_str()));
            }
            v
        };
        f(self) == f(o)
    }

    /// Applies a look change: when `self.look` differs from `old`'s and the covered fields are
    /// untouched (still `old`'s, or all omitted so default), the preset's fields are written.
    /// Otherwise the fields win and `normalize_look` demotes the look.
    pub fn choose_look(&mut self, old: &LwGallery) {
        let untouched = self.same_tone(old) || self.same_tone(&LwGallery::default());
        if self.look != old.look && untouched {
            self.apply_look(self.look);
        }
    }

    /// Writes the preset's covered fields over `self` (`custom` changes nothing).
    pub fn apply_look(&mut self, look: LwLook) {
        let Some(f) = look.fields() else { return };
        if let Ok(mut v) = serde_json::to_value(*self) {
            if let (Some(m), Some(f)) = (v.as_object_mut(), f.as_object()) {
                m.extend(f.clone());
                m.insert("look".into(), look.id().into());
            }
            if let Ok(g) = serde_json::from_value(v) {
                *self = g;
            }
        }
    }

    /// A preset whose fields no longer match becomes `custom`.
    pub fn normalize_look(&mut self) {
        if self.look.tone().is_some_and(|t| !self.same_tone(&t)) {
            self.look = LwLook::Custom;
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    fn validate(&self) -> Result<(), FieldError> {
        if !(self.shadow_gamma.is_finite() && (0.4..=1.0).contains(&self.shadow_gamma)) {
            return Err(FieldError::new("shadow_gamma", "must be 0.4 to 1"));
        }
        if !(self.landscape_threshold.is_finite()
            && (1.0..=2.0).contains(&self.landscape_threshold))
        {
            return Err(FieldError::new("landscape_threshold", "must be 1 to 2"));
        }
        if self.bar_darken > 80 {
            return Err(FieldError::new("bar_darken", "must be 0 to 80"));
        }
        if !(self.dither_strength.is_finite() && (0.0..=1.0).contains(&self.dither_strength)) {
            return Err(FieldError::new("dither_strength", "must be 0 to 1"));
        }
        if self.min_hold_s > 3600 {
            return Err(FieldError::new("min_hold_s", "must be 0 to 3600"));
        }
        if !(self.motion_speed.is_finite() && (0.25..=4.0).contains(&self.motion_speed)) {
            return Err(FieldError::new("motion_speed", "must be 0.25 to 4"));
        }
        for (f, v) in [
            ("floor_day", self.floor_day),
            ("floor_night", self.floor_night),
        ] {
            if !(v.is_finite() && (0.0..=0.6).contains(&v)) {
                return Err(FieldError::new(f, "must be 0 to 0.6"));
            }
        }
        for (f, v, lo, hi) in [
            ("brightness", self.brightness, -0.2, 0.2),
            ("contrast", self.contrast, 0.5, 1.5),
            ("saturation", self.saturation, 0.0, 2.0),
            ("warmth", self.warmth, -1.0, 1.0),
            ("tint", self.tint, -1.0, 1.0),
            ("sharpen", self.sharpen, 0.0, 1.0),
            ("auto_levels_strength", self.auto_levels_strength, 0.0, 1.0),
            ("highlight_rolloff", self.highlight_rolloff, 0.0, 1.0),
            ("display_black_l", self.display_black_l, 0.0, 0.4),
            ("reflectance", self.reflectance, 0.0, 0.3),
            ("peak", self.peak, 0.3, 1.0),
        ] {
            if !(v.is_finite() && (lo..=hi).contains(&v)) {
                return Err(FieldError::new(f, &format!("must be {lo} to {hi}")));
            }
        }
        if !(8..=64).contains(&self.colors) {
            return Err(FieldError::new("colors", "must be 8 to 64"));
        }
        Ok(())
    }
}

/// Hosts the unit may fetch images from besides the Mosaic host.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug, Default)]
#[serde(default)]
pub struct LwImages {
    /// At most 8 host names or IP addresses.
    pub allowed_hosts: Vec<String>,
}

impl LwImages {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    fn validate(&self) -> Result<(), FieldError> {
        if self.allowed_hosts.len() > 8 {
            return Err(FieldError::new("allowed_hosts", "at most 8"));
        }
        for h in &self.allowed_hosts {
            let ok = (1..=253).contains(&h.len())
                && h.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b));
            if !ok {
                return Err(FieldError::new(
                    "allowed_hosts",
                    "must be host names or IPs",
                ));
            }
        }
        Ok(())
    }
}

/// Default typical dryer run, minutes.
pub const DRYER_TYPICAL_MIN: u32 = 60;

/// One Home loop scene: `scene` is one of `HOME_SCENES`, `duration_s` 5-60.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
pub struct LwHomeScene {
    pub scene: String,
    pub enabled: bool,
    pub duration_s: u32,
}

/// Home loop scenes with their default seconds and whether they only show while they have something to say.
pub const HOME_SCENES: [(&str, u32, bool); 9] = [
    ("weather", 20, false),
    ("almanac", 10, false),
    ("calendar", 12, false),
    ("energy", 12, false),
    ("gallery", 20, false),
    ("now_playing", 15, false),
    ("printer", 12, true),
    ("vacuum", 12, true),
    ("air", 10, true),
];

pub fn default_home_loop() -> Vec<LwHomeScene> {
    HOME_SCENES
        .iter()
        .map(|(s, d, _)| LwHomeScene {
            scene: (*s).into(),
            enabled: true,
            duration_s: *d,
        })
        .collect()
}

/// Drops unknown and repeated scenes and puts missing ones back at their default place, so settings
/// written by another release (more or fewer scenes) still load.
pub fn normalize_home_loop(v: Vec<LwHomeScene>) -> Vec<LwHomeScene> {
    let mut out: Vec<LwHomeScene> = Vec::new();
    for e in v {
        if HOME_SCENES.iter().any(|(s, _, _)| *s == e.scene)
            && !out.iter().any(|x| x.scene == e.scene)
        {
            out.push(e);
        }
    }
    for (i, d) in default_home_loop().into_iter().enumerate() {
        if !out.iter().any(|x| x.scene == d.scene) {
            out.insert(i.min(out.len()), d);
        }
    }
    out
}

fn de_home_loop<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<LwHomeScene>, D::Error> {
    Vec::<LwHomeScene>::deserialize(d).map(normalize_home_loop)
}

/// API input is stricter than stored settings: unknown or repeated scenes are errors.
pub fn check_home_loop_input(v: &[LwHomeScene]) -> Result<(), FieldError> {
    for (i, e) in v.iter().enumerate() {
        if !HOME_SCENES.iter().any(|(s, _, _)| *s == e.scene) {
            return Err(FieldError::new(
                &format!("home_loop.{i}.scene"),
                "unknown scene",
            ));
        }
        if v[..i].iter().any(|x| x.scene == e.scene) {
            return Err(FieldError::new(
                &format!("home_loop.{i}.scene"),
                "listed twice",
            ));
        }
    }
    Ok(())
}

fn is_default_home_loop(v: &[LwHomeScene]) -> bool {
    v == default_home_loop()
}

pub(crate) fn validate_home_loop(v: &[LwHomeScene]) -> Result<(), FieldError> {
    if v.len() != HOME_SCENES.len() {
        return Err(FieldError::new("home_loop", "must list every scene once"));
    }
    for (i, e) in v.iter().enumerate() {
        let f = |k: &str| format!("home_loop.{i}.{k}");
        if !HOME_SCENES.iter().any(|(s, _, _)| *s == e.scene) {
            return Err(FieldError::new(&f("scene"), "unknown scene"));
        }
        if v[..i].iter().any(|x| x.scene == e.scene) {
            return Err(FieldError::new(&f("scene"), "listed twice"));
        }
        if !(5..=60).contains(&e.duration_s) {
            return Err(FieldError::new(&f("duration_s"), "must be 5 to 60"));
        }
    }
    let regular_on = v.iter().any(|e| {
        e.enabled
            && e.scene != "now_playing"
            && HOME_SCENES
                .iter()
                .any(|(s, _, cond)| *s == e.scene && !cond)
    });
    if !regular_on {
        return Err(FieldError::new(
            "home_loop",
            "at least one regular scene must stay on",
        ));
    }
    Ok(())
}

/// Most rows the Gallery photo order holds.
pub const GALLERY_ROWS_MAX: usize = 200;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LwGalleryKind {
    /// Whatever photo Mosaic has at the time.
    Mosaic,
    /// A photo from the media library.
    Media,
}

/// One row of the Gallery photo order.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
pub struct LwGalleryRow {
    pub kind: LwGalleryKind,
    /// Media id (`kind: media` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub enabled: bool,
}

impl LwGalleryRow {
    pub fn mosaic() -> Self {
        Self {
            kind: LwGalleryKind::Mosaic,
            id: None,
            enabled: true,
        }
    }

    pub fn media(id: &str) -> Self {
        Self {
            kind: LwGalleryKind::Media,
            id: Some(id.into()),
            enabled: true,
        }
    }

    fn well_formed(&self) -> bool {
        (self.kind == LwGalleryKind::Media) == self.id.is_some()
    }
}

pub fn default_gallery_order() -> Vec<LwGalleryRow> {
    vec![LwGalleryRow::mosaic()]
}

/// Drops malformed rows and the excess; nothing left means the default.
pub fn normalize_gallery_order(mut v: Vec<LwGalleryRow>) -> Vec<LwGalleryRow> {
    v.retain(LwGalleryRow::well_formed);
    v.truncate(GALLERY_ROWS_MAX);
    if v.is_empty() {
        default_gallery_order()
    } else {
        v
    }
}

/// Drops rows whose media is gone; true when something was dropped.
pub fn retain_gallery_media(v: &mut Vec<LwGalleryRow>, exists: impl Fn(&str) -> bool) -> bool {
    let n = v.len();
    v.retain(|r| r.id.as_deref().is_none_or(&exists));
    let changed = v.len() != n;
    if v.is_empty() {
        *v = default_gallery_order();
    }
    changed
}

fn de_gallery_order<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<LwGalleryRow>, D::Error> {
    Vec::<LwGalleryRow>::deserialize(d).map(normalize_gallery_order)
}

fn is_default_gallery_order(v: &[LwGalleryRow]) -> bool {
    v == default_gallery_order()
}

/// API input is stricter than stored settings; `known` says whether a media id is in the library.
pub fn check_gallery_order_input(
    v: &[LwGalleryRow],
    known: impl Fn(&str) -> bool,
) -> Result<(), FieldError> {
    if v.len() > GALLERY_ROWS_MAX {
        return Err(FieldError::new("gallery_order", "at most 200 rows"));
    }
    for (i, r) in v.iter().enumerate() {
        let f = format!("gallery_order.{i}.id");
        match (r.kind, r.id.as_deref()) {
            (LwGalleryKind::Mosaic, None) => {}
            (LwGalleryKind::Mosaic, Some(_)) => {
                return Err(FieldError::new(&f, "a Mosaic row has no id"))
            }
            (LwGalleryKind::Media, Some(id)) if known(id) => {}
            (LwGalleryKind::Media, _) => return Err(FieldError::new(&f, "unknown media")),
        }
    }
    Ok(())
}

fn is_default_dryer_min(v: &u32) -> bool {
    *v == DRYER_TYPICAL_MIN
}

/// Perceptual floor per mode (0.0-0.8).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct LwFloor {
    pub day: f64,
    pub night: f64,
    /// Chroma boost for lifted pixels (1.0-2.0, default 1.0).
    pub chroma_boost: f64,
    /// Spread dark pixels over `floor..floor+spread` instead of clamping (0-0.3, default 0).
    pub spread: f64,
    /// Drive the day/night weight from the pushed illuminance (`ambient.lux`) instead of the clock.
    pub adaptive: bool,
    /// Lux at or below which the night floor applies (adaptive only).
    pub lux_low: f64,
    /// Lux at or above which the day floor applies (adaptive only).
    pub lux_high: f64,
}

impl Default for LwFloor {
    fn default() -> Self {
        Self {
            day: 0.50,
            night: 0.22,
            chroma_boost: 1.6,
            spread: 0.0,
            adaptive: false,
            lux_low: 3.0,
            lux_high: 25.0,
        }
    }
}

impl LwFloor {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Validate for LwFloor {
    fn validate(&self) -> Result<(), FieldError> {
        for (f, v) in [("day", self.day), ("night", self.night)] {
            if !(0.0..=0.8).contains(&v) {
                return Err(FieldError::new(f, "must be 0 to 0.8"));
            }
        }
        if !(self.chroma_boost.is_finite() && (1.0..=2.0).contains(&self.chroma_boost)) {
            return Err(FieldError::new("chroma_boost", "must be 1 to 2"));
        }
        if !(self.spread.is_finite() && (0.0..=0.3).contains(&self.spread)) {
            return Err(FieldError::new("spread", "must be 0 to 0.3"));
        }
        if !(self.lux_low.is_finite()
            && self.lux_low > 0.0
            && self.lux_low < self.lux_high
            && self.lux_high <= 100_000.0)
        {
            return Err(FieldError::new(
                "lux_low",
                "must satisfy 0 < lux_low < lux_high <= 100000",
            ));
        }
        // The remap targets lightness up to floor + spread; keep it inside OKLab L < 1.
        for (f, v) in [("day", self.day), ("night", self.night)] {
            if v + self.spread > 0.95 {
                return Err(FieldError::new(f, "floor + spread must be at most 0.95"));
            }
        }
        Ok(())
    }
}

/// How the world changes (always at a Home loop boundary).
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwRotationMode {
    /// Always `fixed_world`.
    #[default]
    Fixed,
    /// One world per local day from `pool`, no repeats until the bag is empty.
    DailyShuffle,
    /// One of the season's worlds (meteorological seasons; southern hemisphere flipped).
    Season,
    /// A new world from `pool` every Home loop, never the same twice in a row.
    RandomLoop,
}

/// World lists for `season` mode (each at least one world id, at most every known world).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwSeasons {
    pub winter: Vec<String>,
    pub spring: Vec<String>,
    pub summer: Vec<String>,
    pub autumn: Vec<String>,
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

impl Default for LwSeasons {
    fn default() -> Self {
        Self {
            winter: ids(&["snowvillage", "alpine", "aurora", "skyline"]),
            spring: ids(&["lakeside", "forest", "terrace", "marsh", "farm"]),
            summer: ids(&["coast", "reef", "desert", "harbor", "rail"]),
            autumn: ids(&["forest", "farm", "lamp", "tide", "skyline"]),
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwRotation {
    pub mode: LwRotationMode,
    /// World id used by `fixed` (default `skyline`).
    pub fixed_world: String,
    /// World ids used by `daily_shuffle` and `random_loop` (at least one, default the classic ones).
    pub pool: Vec<String>,
    pub seasons: LwSeasons,
    /// How many different worlds one Weather turn of the Home loop shows in `random_loop`, each
    /// for Weather's duration (1-20, default 1). Other modes ignore it.
    pub worlds_in_a_row: u8,
}

impl Default for LwRotation {
    fn default() -> Self {
        Self {
            mode: LwRotationMode::Fixed,
            fixed_world: "skyline".into(),
            // Classic only: a saved pool that names a newer world is refused by an older app.
            pool: ids(&crate::lw::world::CLASSIC_IDS),
            seasons: LwSeasons::default(),
            worlds_in_a_row: 1,
        }
    }
}

impl LwRotation {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Validate for LwRotation {
    fn validate(&self) -> Result<(), FieldError> {
        let known = |f: &str, v: &[String], need: bool| {
            let max = crate::lw::world::WORLD_IDS.len();
            if v.len() > max {
                return Err(FieldError::new(f, &format!("at most {max} worlds")));
            }
            if need && v.is_empty() {
                return Err(FieldError::new(f, "must not be empty"));
            }
            match v
                .iter()
                .find(|w| !crate::lw::world::WORLD_IDS.contains(&w.as_str()))
            {
                Some(w) => Err(FieldError::new(f, &format!("unknown world {w:?}"))),
                None => Ok(()),
            }
        };
        if !crate::lw::world::WORLD_IDS.contains(&self.fixed_world.as_str()) {
            return Err(FieldError::new("fixed_world", "unknown world"));
        }
        let pool_used = matches!(
            self.mode,
            LwRotationMode::DailyShuffle | LwRotationMode::RandomLoop
        );
        if !(1..=20).contains(&self.worlds_in_a_row) {
            return Err(FieldError::new("worlds_in_a_row", "must be 1-20"));
        }
        known("pool", &self.pool, pool_used)?;
        let season = self.mode == LwRotationMode::Season;
        let s = &self.seasons;
        for (n, v) in [
            ("winter", &s.winter),
            ("spring", &s.spring),
            ("summer", &s.summer),
            ("autumn", &s.autumn),
        ] {
            known(&format!("seasons.{n}"), v, season)?;
        }
        Ok(())
    }
}

/// NTP servers handed to chrony. The default equals the OS boot-script seed, so an
/// untouched settings file behaves the same as one with these values stored.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwTime {
    /// At most 4 hostnames or IPs; chrony prefers these.
    pub primary: Vec<String>,
    /// At most 8 hostnames or IPs.
    pub backup: Vec<String>,
    /// Also use DHCP-supplied servers, as backups.
    pub dhcp_backups: bool,
    /// Precision time from a PTP grandmaster; chrony stays in charge until it proves itself.
    pub ptp: LwPtp,
}

/// PTP transport; must match the grandmaster.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum LwPtpTransport {
    /// UDP over IPv4 (multicast 224.0.1.129).
    #[default]
    Udpv4,
    /// IEEE 802.3 layer 2.
    L2,
}

/// Precision time protocol client (linuxptp, software timestamping, wired only).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case", default)]
pub struct LwPtp {
    pub enabled: bool,
    /// Wired interface name, or `auto` to pick the first wired port.
    pub interface: String,
    /// PTP domain number, 0 to 127.
    #[schema(minimum = 0, maximum = 127)]
    pub domain: u8,
    pub transport: LwPtpTransport,
}

impl Default for LwPtp {
    fn default() -> Self {
        Self {
            enabled: false,
            interface: "auto".into(),
            domain: 0,
            transport: LwPtpTransport::Udpv4,
        }
    }
}

impl Validate for LwPtp {
    fn validate(&self) -> Result<(), FieldError> {
        let i = &self.interface;
        if i.is_empty()
            || i.len() > 15
            || !i
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return Err(FieldError::new(
                "ptp.interface",
                "must be 1 to 15 lowercase letters or digits",
            ));
        }
        if self.domain > 127 {
            return Err(FieldError::new("ptp.domain", "must be 0 to 127"));
        }
        Ok(())
    }
}

impl Default for LwTime {
    fn default() -> Self {
        Self {
            primary: vec!["time1.google.com".into()],
            backup: ["time2", "time3", "time4"]
                .map(|h| format!("{h}.google.com"))
                .into(),
            dhcp_backups: true,
            ptp: LwPtp::default(),
        }
    }
}

/// Hostname (labels of letters, digits, `-`, separated by `.`) or an IP literal.
pub(crate) fn valid_host(h: &str) -> bool {
    if h.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    !h.is_empty()
        && h.len() <= 253
        && h.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

impl Validate for LwTime {
    fn validate(&self) -> Result<(), FieldError> {
        for (f, v, max) in [("primary", &self.primary, 4), ("backup", &self.backup, 8)] {
            if v.len() > max {
                return Err(FieldError::new(f, &format!("at most {max} servers")));
            }
            if v.iter().any(|h| !valid_host(h)) {
                return Err(FieldError::new(f, "must be hostnames or IP addresses"));
            }
        }
        self.ptp.validate()
    }
}

impl Default for LwSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            site: None,
            clock: LwClock::default(),
            night: LwNight::default(),
            temp_unit: LwTempUnit::Auto,
            time: LwTime::default(),
            rotation: LwRotation::default(),
            dryer_typical_min: DRYER_TYPICAL_MIN,
            home_loop: default_home_loop(),
            gallery_order: default_gallery_order(),
            floor: LwFloor::default(),
            mosaic: LwMosaic::default(),
            gallery: LwGallery::default(),
            images: LwImages::default(),
            ride: LwRideSettings::default(),
        }
    }
}

impl LwSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Validate for LwSettings {
    fn validate(&self) -> Result<(), FieldError> {
        if !(1..=600).contains(&self.dryer_typical_min) {
            return Err(FieldError::new("dryer_typical_min", "must be 1 to 600"));
        }
        if let Some(s) = &self.site {
            if !(-90.0..=90.0).contains(&s.lat) {
                return Err(FieldError::new("site.lat", "must be -90 to 90"));
            }
            if !(-180.0..=180.0).contains(&s.lon) {
                return Err(FieldError::new("site.lon", "must be -180 to 180"));
            }
        }
        for (f, v) in [
            ("night.start", &self.night.start),
            ("night.end", &self.night.end),
        ] {
            if !valid_hhmm(v) {
                return Err(FieldError::new(f, "must be HH:MM"));
            }
        }
        if !(1..=100).contains(&self.night.brightness_pct) {
            return Err(FieldError::new("night.brightness_pct", "must be 1-100"));
        }
        validate_home_loop(&self.home_loop)?;
        check_gallery_order_input(&self.gallery_order, |_| true)?;
        self.time.validate().map_err(|e| e.under("time"))?;
        self.rotation.validate().map_err(|e| e.under("rotation"))?;
        self.floor.validate().map_err(|e| e.under("floor"))?;
        self.mosaic.validate().map_err(|e| e.under("mosaic"))?;
        self.gallery.validate().map_err(|e| e.under("gallery"))?;
        self.images.validate().map_err(|e| e.under("images"))?;
        self.ride.validate().map_err(|e| e.under("ride"))?;
        Ok(())
    }
}

impl Settings {
    pub(crate) fn normalize(&mut self) {
        self.fans.iter_mut().for_each(FanSettings::normalize);
        self.living_window.gallery.normalize_look();
    }
}

impl Validate for Settings {
    fn validate(&self) -> Result<(), FieldError> {
        self.panel.validate().map_err(|e| e.under("panel"))?;
        self.strip.validate().map_err(|e| e.under("strip"))?;
        for (i, f) in self.fans.iter().enumerate() {
            f.validate().map_err(|e| e.under(&format!("fans[{i}]")))?;
        }
        self.power.validate().map_err(|e| e.under("power"))?;
        self.telemetry
            .validate()
            .map_err(|e| e.under("telemetry"))?;
        self.network.validate().map_err(|e| e.under("network"))?;
        self.living_window
            .validate()
            .map_err(|e| e.under("living_window"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn strip_sampling_settings_validate() {
        assert!(StripSettings::default().validate().is_ok());
        let bad = |f: fn(&mut StripSettings)| {
            let mut s = StripSettings::default();
            f(&mut s);
            s.validate().unwrap_err().field
        };
        assert_eq!(bad(|s| s.saturation = 2.5), "saturation");
        assert_eq!(bad(|s| s.saturation = -0.1), "saturation");
        assert_eq!(bad(|s| s.smoothing_ms = 2001), "smoothing_ms");
        // Old stored settings without the new keys still load.
        let s: StripSettings = serde_json::from_str(r#"{"on":true}"#).unwrap();
        assert_eq!(s.smoothing_ms, 200);
    }

    use super::*;

    #[test]
    fn gallery_photo_settings_default_omitted_and_validated() {
        let mut s = LwSettings::default();
        assert_eq!(s.gallery.portrait, LwPortrait::CropFit);
        assert_eq!(s.gallery.palette, LwPalette::Adaptive);
        assert!(!serde_json::to_string(&s).unwrap().contains("shadow_gamma"));
        s.gallery.portrait = LwPortrait::Skip;
        s.gallery.shadow_gamma = 0.5;
        s.gallery.auto_levels = false;
        let j = serde_json::to_string(&s).unwrap();
        assert!(j.contains("\"portrait\":\"skip\"") && j.contains("shadow_gamma"));
        assert!(j.contains("\"auto_levels\":false"));
        assert!(LwGallery::default().auto_levels);
        // Fine-tuning ranges: the ends are valid, defaults are omitted.
        let mut t = LwSettings::default();
        (t.gallery.brightness, t.gallery.contrast) = (-0.2, 1.5);
        (t.gallery.saturation, t.gallery.colors) = (0.0, 64);
        (t.gallery.warmth, t.gallery.tint) = (1.0, -1.0);
        (t.gallery.sharpen, t.gallery.highlight_rolloff) = (1.0, 1.0);
        t.gallery.auto_levels_strength = 0.0;
        t.validate().unwrap();
        t.gallery.colors = 8;
        t.validate().unwrap();
        let back: LwSettings = serde_json::from_str(&j).unwrap();
        assert_eq!(back.gallery, s.gallery);
        for (f, set) in [
            (
                "gallery.shadow_gamma",
                (|g: &mut LwGallery| g.shadow_gamma = 0.3) as fn(&mut LwGallery),
            ),
            ("gallery.shadow_gamma", |g| g.shadow_gamma = f64::NAN),
            ("gallery.floor_day", |g| g.floor_day = 0.7),
            ("gallery.floor_night", |g| g.floor_night = -0.1),
            ("gallery.landscape_threshold", |g| {
                g.landscape_threshold = 0.9
            }),
            ("gallery.landscape_threshold", |g| {
                g.landscape_threshold = 2.5
            }),
            ("gallery.bar_darken", |g| g.bar_darken = 81),
            ("gallery.dither_strength", |g| g.dither_strength = 1.5),
            ("gallery.min_hold_s", |g| g.min_hold_s = 3601),
            ("gallery.motion_speed", |g| g.motion_speed = 0.1),
            ("gallery.motion_speed", |g| g.motion_speed = 5.0),
            ("gallery.brightness", |g| g.brightness = 0.3),
            ("gallery.contrast", |g| g.contrast = 0.4),
            ("gallery.saturation", |g| g.saturation = 2.1),
            ("gallery.warmth", |g| g.warmth = -1.1),
            ("gallery.tint", |g| g.tint = f64::NAN),
            ("gallery.sharpen", |g| g.sharpen = 1.1),
            ("gallery.colors", |g| g.colors = 7),
            ("gallery.colors", |g| g.colors = 65),
            ("gallery.auto_levels_strength", |g| {
                g.auto_levels_strength = -0.1
            }),
            ("gallery.highlight_rolloff", |g| g.highlight_rolloff = 2.0),
        ] {
            let mut s = LwSettings::default();
            set(&mut s.gallery);
            assert_eq!(s.validate().unwrap_err().field, f);
        }
    }

    #[test]
    fn gallery_group_new_fields_round_trip_and_old_values_read() {
        let g: LwGallery = serde_json::from_str(
            r#"{"portrait_crop_aspect":1.2,"dither":"fs","motion":"follow_mosaic","bar_fill":"solid_dominant","focus":"upper_third","landscape":"fit"}"#,
        )
        .unwrap();
        assert_eq!(g.portrait_crop_aspect, LwCropAspect::Square);
        assert_eq!(g.dither, LwDither::Fs);
        assert_eq!(g.motion, LwMotion::FollowMosaic);
        let j = serde_json::to_string(&g).unwrap();
        assert!(j.contains("\"dither\":\"floyd_steinberg\"") && j.contains("\"1:1\""));
        for (n, want) in [
            ("0.8", LwCropAspect::FourFive),
            ("0.76", LwCropAspect::ThreeFour),
        ] {
            let g: LwGallery =
                serde_json::from_str(&format!("{{\"portrait_crop_aspect\":{n}}}")).unwrap();
            assert_eq!(g.portrait_crop_aspect, want);
        }
        let g: LwGallery = serde_json::from_str(r#"{"portrait_crop_aspect":"4:5"}"#).unwrap();
        assert_eq!(g.portrait_crop_aspect, LwCropAspect::FourFive);
        assert!(serde_json::from_str::<LwGallery>(r#"{"portrait_crop_aspect":"2:1"}"#).is_err());
    }

    #[test]
    fn mosaic_defaults_omitted_and_key_never_shown() {
        let s = LwSettings::default();
        let j = serde_json::to_string(&s).unwrap();
        for k in ["mosaic", "gallery", "images", "api_key"] {
            assert!(!j.contains(k), "{k}");
        }
        let m = LwMosaic {
            api_key: "sk_x".into(),
            ..LwMosaic::default()
        };
        let r = m.redacted();
        assert!(r.api_key.is_empty() && r.has_api_key);
        let j = serde_json::to_string(&r).unwrap();
        assert!(!j.contains("sk_x") && !j.contains("\"api_key\""), "{j}");
        // An empty key on a PUT keeps the old one; clear_api_key drops it.
        let keep = LwMosaic::default().merged(&m);
        assert_eq!(keep.api_key, "sk_x");
        let cleared = LwMosaic {
            clear_api_key: true,
            ..LwMosaic::default()
        }
        .merged(&m);
        assert!(cleared.api_key.is_empty());
        assert!(!format!("{m:?}").contains("sk_x"));
        // has_api_key from a client is never stored.
        let p: LwMosaic = serde_json::from_str(r#"{"has_api_key": true}"#).unwrap();
        assert!(!p.merged(&LwMosaic::default()).has_api_key);
    }

    #[test]
    fn lw_floor_validation_and_default_omitted() {
        let mut s = LwSettings::default();
        assert!(!serde_json::to_string(&s).unwrap().contains("floor"));
        s.floor.night = 0.3;
        assert!(serde_json::to_string(&s).unwrap().contains("floor"));
        assert!(s.validate().is_ok());
        for bad in [-0.01, 0.81, f64::NAN, f64::INFINITY] {
            s.floor.day = bad;
            assert_eq!(s.validate().unwrap_err().field, "floor.day");
        }
        s.floor = LwFloor::default();
        assert!(!serde_json::to_string(&s).unwrap().contains("floor"));
        s.floor.chroma_boost = 1.5;
        assert!(serde_json::to_string(&s).unwrap().contains("chroma_boost"));
        assert!(s.validate().is_ok());
        for bad in [0.99, 2.01, f64::NAN, f64::INFINITY] {
            s.floor.chroma_boost = bad;
            assert_eq!(s.validate().unwrap_err().field, "floor.chroma_boost");
        }
        s.floor = LwFloor::default();
        s.floor.day = 0.8;
        s.floor.spread = 0.2;
        assert_eq!(s.validate().unwrap_err().field, "floor.day");
        s.floor.spread = 0.1;
        assert!(s.validate().is_ok());
        s.floor = LwFloor::default();
        s.floor.chroma_boost = 1.6;
        assert!(!serde_json::to_string(&s).unwrap().contains("floor"));
        s.floor.spread = 0.1;
        assert!(serde_json::to_string(&s).unwrap().contains("spread"));
        assert!(s.validate().is_ok());
        for bad in [-0.01, 0.31, f64::NAN, f64::INFINITY] {
            s.floor.spread = bad;
            assert_eq!(s.validate().unwrap_err().field, "floor.spread");
        }
    }

    #[test]
    fn lw_floor_adaptive_validation_and_default_omitted() {
        let mut s = LwSettings::default();
        s.floor.adaptive = true;
        assert!(serde_json::to_string(&s).unwrap().contains("adaptive"));
        assert!(s.validate().is_ok());
        s.floor = LwFloor::default();
        s.floor.lux_high = 1000.0;
        assert!(serde_json::to_string(&s).unwrap().contains("lux_high"));
        assert!(s.validate().is_ok());
        for (lo, hi) in [
            (0.0, 400.0),
            (-1.0, 400.0),
            (400.0, 400.0),
            (500.0, 400.0),
            (5.0, 100_001.0),
            (f64::NAN, 400.0),
            (5.0, f64::INFINITY),
        ] {
            s.floor.lux_low = lo;
            s.floor.lux_high = hi;
            assert_eq!(s.validate().unwrap_err().field, "floor.lux_low");
        }
        s.floor.lux_low = 5.0;
        s.floor.lux_high = 100_000.0;
        assert!(s.validate().is_ok());
    }

    #[test]
    fn lw_rotation_validation_and_default_omitted() {
        let mut s = LwSettings::default();
        assert!(s.rotation.is_default());
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("rotation"));
        assert_eq!(serde_json::from_str::<LwSettings>("{}").unwrap(), s);
        s.rotation.mode = LwRotationMode::Season;
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"mode\":\"season\""));
        assert_eq!(serde_json::from_str::<LwSettings>(&json).unwrap(), s);
        assert!(s.validate().is_ok());
        s.rotation.seasons.winter.clear();
        assert!(s.validate().is_err());
        s.rotation.mode = LwRotationMode::Fixed;
        assert!(s.validate().is_ok(), "empty lists are fine while unused");
        s.rotation.fixed_world = "nope".into();
        assert!(s.validate().is_err());
        s.rotation.fixed_world = "orbit".into();
        s.rotation.pool = vec!["tide".into(), "x".into()];
        assert!(s.validate().is_err());
        s.rotation.pool = vec!["tide".into(); crate::lw::world::WORLD_IDS.len() + 1];
        assert!(s.validate().is_err());
        s.rotation.mode = LwRotationMode::RandomLoop;
        s.rotation.pool = vec![];
        assert!(s.validate().is_err());
        s.rotation.pool = vec!["tide".into()];
        assert!(s.validate().is_ok());
    }

    #[test]
    fn lw_home_loop_validation_and_default_omitted() {
        let mut s = LwSettings::default();
        assert!(!serde_json::to_string(&s).unwrap().contains("home_loop"));
        assert!(s.validate().is_ok());
        s.home_loop.swap(0, 3);
        assert!(s.validate().is_ok());
        assert!(serde_json::to_string(&s).unwrap().contains("home_loop"));
        let ok = s.home_loop.clone();
        s.home_loop[0].scene = "nope".into();
        assert!(s
            .validate()
            .unwrap_err()
            .to_string()
            .contains("home_loop.0.scene"));
        s.home_loop = ok.clone();
        s.home_loop[1].scene = s.home_loop[0].scene.clone();
        assert!(s.validate().is_err());
        s.home_loop = ok.clone();
        s.home_loop[0].duration_s = 4;
        assert!(s.validate().is_err());
        s.home_loop[0].duration_s = 61;
        assert!(s.validate().is_err());
        s.home_loop = ok.clone();
        s.home_loop.pop();
        assert!(s.validate().is_err());
        s.home_loop = ok;
        for e in &mut s.home_loop {
            e.enabled = ["printer", "vacuum", "air"].contains(&e.scene.as_str());
        }
        assert!(s.validate().is_err());
    }

    #[test]
    fn lw_gallery_order_default_is_omitted_and_empty_falls_back() {
        let mut s = LwSettings::default();
        assert_eq!(s.gallery_order, default_gallery_order());
        assert!(!serde_json::to_string(&s).unwrap().contains("gallery_order"));
        s.gallery_order = vec![LwGalleryRow::media("a"), LwGalleryRow::mosaic()];
        let j = serde_json::to_string(&s).unwrap();
        assert!(
            j.contains(r#"{"kind":"media","id":"a","enabled":true}"#),
            "{j}"
        );
        assert!(j.contains(r#"{"kind":"mosaic","enabled":true}"#), "{j}");
        assert_eq!(serde_json::from_str::<LwSettings>(&j).unwrap(), s);
        s.validate().unwrap();
        // All rows off is allowed: Gallery just leaves the loop.
        s.gallery_order.iter_mut().for_each(|r| r.enabled = false);
        s.validate().unwrap();
        // Stored: empty and malformed rows fall back; the list is capped.
        let load = |j: &str| serde_json::from_str::<LwSettings>(j).unwrap().gallery_order;
        assert_eq!(load(r#"{"gallery_order":[]}"#), default_gallery_order());
        assert_eq!(
            load(r#"{"gallery_order":[{"kind":"media","enabled":true}]}"#),
            default_gallery_order()
        );
        let many = vec![LwGalleryRow::mosaic(); 201];
        assert_eq!(normalize_gallery_order(many.clone()).len(), 200);
        // Input: strict.
        let known = |id: &str| id == "a";
        assert!(check_gallery_order_input(&many, known).is_err());
        assert!(check_gallery_order_input(&[LwGalleryRow::media("a")], known).is_ok());
        let e = check_gallery_order_input(&[LwGalleryRow::media("b")], known).unwrap_err();
        assert!(e.to_string().contains("gallery_order.0.id"), "{e}");
        let mut v = vec![LwGalleryRow::media("b"), LwGalleryRow::media("a")];
        assert!(retain_gallery_media(&mut v, known));
        assert_eq!(v, [LwGalleryRow::media("a")]);
        assert!(retain_gallery_media(&mut v, |_| false));
        assert_eq!(v, default_gallery_order());
    }

    #[test]
    fn lw_home_loop_loads_leniently_and_input_is_strict() {
        let j = r#"{"home_loop":[{"scene":"gallery","enabled":false,"duration_s":9},{"scene":"bogus","enabled":true,"duration_s":9},{"scene":"gallery","enabled":true,"duration_s":9},{"scene":"weather","enabled":true,"duration_s":20}]}"#;
        let s: LwSettings = serde_json::from_str(j).unwrap();
        assert!(s.validate().is_ok());
        let ids: Vec<&str> = s.home_loop.iter().map(|e| e.scene.as_str()).collect();
        assert_eq!(ids.len(), HOME_SCENES.len());
        assert_eq!(ids[0], "gallery");
        assert!(ids.contains(&"weather") && ids.contains(&"air"));
        assert!(!s.home_loop[0].enabled);
        assert!(check_home_loop_input(&[LwHomeScene {
            scene: "bogus".into(),
            enabled: true,
            duration_s: 9
        }])
        .is_err());
        let mut d = default_home_loop();
        assert!(check_home_loop_input(&d).is_ok());
        d[1] = d[0].clone();
        assert!(check_home_loop_input(&d).is_err());
        // Now playing alone does not satisfy "one regular scene".
        let mut l = default_home_loop();
        for e in &mut l {
            e.enabled = e.scene == "now_playing";
        }
        assert!(validate_home_loop(&l).is_err());
    }

    #[test]
    fn lw_dryer_typical_min_default_omitted() {
        let mut s = LwSettings::default();
        assert_eq!(s.dryer_typical_min, 60);
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("dryer_typical_min"));
        assert_eq!(serde_json::from_str::<LwSettings>("{}").unwrap(), s);
        s.dryer_typical_min = 45;
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"dryer_typical_min\":45"));
        assert_eq!(serde_json::from_str::<LwSettings>(&json).unwrap(), s);
        assert!(s.validate().is_ok());
        for bad in [0, 601] {
            s.dryer_typical_min = bad;
            assert!(s.validate().is_err());
        }
    }

    #[test]
    fn lw_ride_ftp_default_omitted_and_range_checked() {
        let mut s = LwSettings::default();
        assert_eq!(s.ride.ftp_w, 200);
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("ride"));
        assert_eq!(serde_json::from_str::<LwSettings>("{}").unwrap(), s);
        s.ride.ftp_w = 250;
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"ride\":{\"ftp_w\":250}"));
        assert_eq!(serde_json::from_str::<LwSettings>(&json).unwrap(), s);
        assert!(s.validate().is_ok());
        for ok in [50, 1000] {
            s.ride.ftp_w = ok;
            assert!(s.validate().is_ok());
        }
        for bad in [0, 49, 1001] {
            s.ride.ftp_w = bad;
            assert_eq!(s.validate().unwrap_err().field, "ride.ftp_w");
        }
    }

    #[test]
    fn lw_night_enabled_default_omitted() {
        let mut s = LwSettings::default();
        assert!(s.night.enabled);
        assert!(!serde_json::to_string(&s)
            .unwrap()
            .contains("enabled\":true,\"start"));
        let json = serde_json::to_string(&s.night).unwrap();
        assert!(!json.contains("enabled"));
        assert!(serde_json::from_str::<LwNight>("{}").unwrap().enabled);
        s.night.enabled = false;
        let json = serde_json::to_string(&s.night).unwrap();
        assert!(json.contains("\"enabled\":false"));
        assert_eq!(serde_json::from_str::<LwNight>(&json).unwrap(), s.night);
    }

    #[test]
    fn lw_time_validation() {
        let mut s = LwSettings::default();
        assert!(s.is_default() && s.validate().is_ok());
        s.time.primary = vec!["10.0.0.1".into(), "fe80::1".into(), "a-b.example".into()];
        assert!(s.validate().is_ok());
        for bad in ["", "-a.com", "a b", "a..b", "x;rm"] {
            s.time.backup = vec![bad.into()];
            assert!(s.validate().is_err(), "{bad}");
        }
        s.time.backup = vec![];
        s.time.primary = vec!["a.b".into(); 5];
        assert!(s.validate().is_err());
    }

    #[test]
    fn hw_brightness_scales_by_cap() {
        for (b, cap, hw) in [
            (100, 50, 50),
            (50, 50, 25),
            (1, 50, 1),
            (1, 1, 1),
            (100, 100, 100),
            (33, 70, 23),
        ] {
            let p = PanelSettings {
                brightness: b,
                brightness_cap: cap,
                ..Default::default()
            };
            assert_eq!(p.hw_brightness(), hw, "({b},{cap})");
        }
    }

    #[test]
    fn brightness_cap_0_and_101_rejected() {
        for cap in [0, 101] {
            let p = PanelSettings {
                brightness_cap: cap,
                ..Default::default()
            };
            assert_eq!(p.validate().unwrap_err().field, "brightness_cap");
        }
        for cap in [1, 100] {
            let p = PanelSettings {
                brightness_cap: cap,
                ..Default::default()
            };
            assert!(p.validate().is_ok());
        }
    }

    #[test]
    fn power_rejects_no_budget() {
        let d = PowerSettings::default;
        assert!(d().validate().is_ok());
        for (p, f) in [
            (
                PowerSettings {
                    pi_reserve_a: 7.0,
                    ..d()
                },
                "pi_reserve_a",
            ),
            (
                PowerSettings {
                    pi_reserve_a: 8.0,
                    ..d()
                },
                "pi_reserve_a",
            ),
            (
                PowerSettings {
                    lead_budget_a: 0.0,
                    ..d()
                },
                "lead_budget_a",
            ),
            (
                PowerSettings {
                    panel_curve: [(10.0, 1.0), (100.0, 2.0)]
                        .map(|(brightness_pct, amps)| PanelCurvePoint {
                            brightness_pct,
                            amps,
                        })
                        .to_vec(),
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: [(0.0, 1.0), (90.0, 2.0)]
                        .map(|(brightness_pct, amps)| PanelCurvePoint {
                            brightness_pct,
                            amps,
                        })
                        .to_vec(),
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: [(0.0, 0.0), (100.0, 0.0)]
                        .map(|(brightness_pct, amps)| PanelCurvePoint {
                            brightness_pct,
                            amps,
                        })
                        .to_vec(),
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: [(0.0, 1.0), (100.0, f32::NAN)]
                        .map(|(brightness_pct, amps)| PanelCurvePoint {
                            brightness_pct,
                            amps,
                        })
                        .to_vec(),
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: vec![],
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: vec![
                        PanelCurvePoint {
                            brightness_pct: 0.0,
                            amps: 2.0,
                        },
                        PanelCurvePoint {
                            brightness_pct: 100.0,
                            amps: 1.0,
                        },
                    ],
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: vec![
                        PanelCurvePoint {
                            brightness_pct: 50.0,
                            amps: 1.0,
                        },
                        PanelCurvePoint {
                            brightness_pct: 50.0,
                            amps: 2.0,
                        },
                    ],
                    ..d()
                },
                "panel_curve",
            ),
            (
                PowerSettings {
                    panel_curve: vec![
                        PanelCurvePoint {
                            brightness_pct: 0.0,
                            amps: 1.0,
                        },
                        PanelCurvePoint {
                            brightness_pct: 101.0,
                            amps: 2.0,
                        },
                    ],
                    ..d()
                },
                "panel_curve",
            ),
        ] {
            assert_eq!(p.validate().unwrap_err().field, f);
        }
    }

    #[test]
    fn text_rejects_control_chars() {
        for t in ["a\nb", "a\tb", "a\u{7}"] {
            let c = Content::Text {
                text: t.into(),
                color: Rgb { r: 1, g: 2, b: 3 },
            };
            assert_eq!(c.validate().unwrap_err().field, "text");
        }
        let ok = Content::Text {
            text: "plain é".into(),
            color: Rgb { r: 1, g: 2, b: 3 },
        };
        assert!(ok.validate().is_ok());
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn capability_names_match_enums() {
        // Exhaustive matches: adding a variant breaks compilation here.
        fn c_idx(c: &Content) -> usize {
            match c {
                Content::Blank => 0,
                Content::Solid { .. } => 1,
                Content::Text { .. } => 2,
                Content::TestPattern => 3,
                Content::Page { .. } => 4,
                Content::Playlist { .. } => 5,
            }
        }
        fn e_idx(e: StripEffect) -> usize {
            match e {
                StripEffect::Solid => 0,
                StripEffect::Rainbow => 1,
                StripEffect::Breathe => 2,
                StripEffect::Scene => 3,
                StripEffect::Motion => 4,
            }
        }
        let rgb = Rgb { r: 0, g: 0, b: 0 };
        let cs = [
            Content::Blank,
            Content::Solid { color: rgb },
            Content::Text {
                text: String::new(),
                color: rgb,
            },
            Content::TestPattern,
            Content::Page { id: String::new() },
            Content::Playlist { id: String::new() },
        ];
        assert_eq!(cs.len(), CONTENT_TYPES.len());
        {
            use crate::library::{PageKind as K, PAGE_TYPES};
            fn k_idx(k: &K) -> usize {
                match k {
                    K::Text { .. } => 0,
                    K::Value { .. } => 1,
                    K::Icon { .. } => 2,
                    K::Image { .. } => 3,
                    K::Progress { .. } => 4,
                    K::Graph { .. } => 5,
                    K::Clock { .. } => 6,
                }
            }
            let s = String::new;
            let ks = [
                K::Text {
                    text: s(),
                    color: rgb,
                    icon: None,
                },
                K::Value {
                    label: s(),
                    value: s(),
                    unit: s(),
                    color: rgb,
                    icon: None,
                },
                K::Icon {
                    icon: s(),
                    text: None,
                    color: rgb,
                },
                K::Image { media: s() },
                K::Progress {
                    label: s(),
                    percent: 0.0,
                    color: rgb,
                    bar: rgb,
                },
                K::Graph {
                    label: s(),
                    points: vec![],
                    color: rgb,
                    min: None,
                    max: None,
                },
                K::Clock {
                    h24: true,
                    seconds: true,
                    date: true,
                    color: rgb,
                },
            ];
            assert_eq!(ks.len(), PAGE_TYPES.len());
            for k in &ks {
                let v = serde_json::to_value(k).unwrap();
                assert_eq!(v["type"], PAGE_TYPES[k_idx(k)]);
            }
        }
        for c in &cs {
            let v = serde_json::to_value(c).unwrap();
            assert_eq!(v["type"], CONTENT_TYPES[c_idx(c)]);
        }
        let es = [
            StripEffect::Solid,
            StripEffect::Rainbow,
            StripEffect::Breathe,
            StripEffect::Scene,
            StripEffect::Motion,
        ];
        assert_eq!(es.len(), STRIP_EFFECTS.len());
        for e in es {
            assert_eq!(serde_json::to_value(e).unwrap(), STRIP_EFFECTS[e_idx(e)]);
        }
    }

    #[test]
    fn motion_intensity_defaults_to_75_and_is_bounded() {
        let s: StripSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.motion_intensity, 75);
        let bad = StripSettings {
            motion_intensity: 101,
            ..s
        };
        assert_eq!(bad.validate().unwrap_err().field, "motion_intensity");
    }

    #[test]
    fn settings_without_living_window_round_trip_identically() {
        let json = serde_json::to_vec_pretty(&Settings::default()).unwrap();
        assert!(!String::from_utf8_lossy(&json).contains("living_window"));
        let back: Settings = serde_json::from_slice(&json).unwrap();
        assert_eq!(serde_json::to_vec_pretty(&back).unwrap(), json);
        let mut lw = back;
        lw.living_window.enabled = true;
        assert!(serde_json::to_string(&lw)
            .unwrap()
            .contains("living_window"));
        assert!(lw.validate().is_ok());
        lw.living_window.night.start = "25:00".into();
        assert!(lw.validate().is_err());
    }
}

/// JSON merge-patch (RFC 7396): objects merge recursively, `null` removes the key (so it takes
/// its default), anything else replaces. A tagged object whose `type` differs from the current
/// one replaces it whole, so stale fields of the old variant do not leak in.
pub fn merge_patch(target: &mut serde_json::Value, patch: serde_json::Value) {
    use serde_json::Value;
    let Value::Object(p) = patch else {
        *target = patch;
        return;
    };
    let retag = matches!(
        (target.get("type"), p.get("type")),
        (Some(a), Some(b)) if a != b
    );
    if retag || !target.is_object() {
        *target = Value::Object(Default::default());
    }
    let Value::Object(t) = target else { return };
    for (k, v) in p {
        if v.is_null() {
            t.remove(&k);
        } else {
            merge_patch(t.entry(k).or_insert(Value::Null), v);
        }
    }
}
