//! S9 air scene (REF L2349-2408): world backdrop, outdoor haze dither, PM2.5 readout, fan, filter.
//! TODO(A): port `fanIcon`/`miniFan`/`houseIcon`/`scenes.air` and the strip. Parity: `sc-air-*`.
//! The backdrop is `world::skyline::draw_world` (tod day, wx clear, clouds 2, lit 0.1).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{p, Rgb};
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct AirView {
    /// PM2.5 indoor / outdoor, ug/m3, rounded for display (REF 48 / 6).
    pub indoor: f64,
    pub outdoor: f64,
    /// Fan speed 1..3 = `ceil(pct / 33.4)` clamped (REF 3).
    pub fan: u8,
    /// Preset label (REF `Manual`); empty when unknown.
    pub preset: String,
    /// Filter life 0..100 (REF 23).
    pub filter: f64,
}

impl AirView {
    /// REF defaults `{indoor:48, outdoor:6, fan:3, preset:'Manual', filter:23}` with overrides.
    pub fn from_ref(indoor: f64, outdoor: f64, fan: u8, preset: &str, filter: f64) -> Self {
        AirView {
            indoor,
            outdoor,
            fan: fan.clamp(1, 3),
            preset: preset.to_string(),
            filter,
        }
    }

    pub fn fan_speed(pct: f64) -> u8 {
        (pct / 33.4).ceil().clamp(1.0, 3.0) as u8
    }

    /// Conditional card: indoor >= 12, outdoor >= 35, or fan speed 3. `None` when the block is
    /// missing/stale or the condition is false.
    pub fn from_data(d: &LwData, now: Instant) -> Option<Self> {
        // TODO(A): missing fields: treat as 0 for the condition; show `--` is out of scope.
        let a = d.air(now)?;
        let v = AirView::from_ref(
            a.indoor_pm25.unwrap_or(0.0).round(),
            a.outdoor_pm25.unwrap_or(0.0).round(),
            Self::fan_speed(a.fan_pct.unwrap_or(0.0)),
            a.preset.as_deref().unwrap_or(""),
            a.filter_pct.unwrap_or(100.0).round(),
        );
        (v.indoor >= 12.0 || v.outdoor >= 35.0 || v.fan == 3).then_some(v)
    }
}

pub struct AirScene {
    pub view: AirView,
    t: f64,
}

impl AirScene {
    pub fn new(view: AirView) -> Self {
        AirScene { view, t: 0.0 }
    }
}

/// TODO(A): REF `scenes.air.draw` (needs `c.amb` for the world backdrop: take it from `FrameCtx`).
pub fn render(cv: &mut Canvas, t: f64, v: &AirView, c: &mut FrameCtx) {
    let _ = (cv, t, v, c);
}

/// TODO(A): REF `scenes.air.strip`.
pub fn strip(v: &AirView) -> Vec<Rgb> {
    let _ = v;
    strip_color(p::OK, 0.6)
}

impl Scene for AirScene {
    fn id(&self) -> &'static str {
        "air"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        let t = c.t;
        render(cv, t, &self.view, c);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(&self.view)
    }
}
