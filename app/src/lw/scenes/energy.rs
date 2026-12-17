//! S8 energy scene (REF L2805-2895): stacked circuit bar, bus animation, sparkline, UPS row,
//! outage mode. TODO(B): port `ESEG`, `CHART` (mulberry32 `rng(3)` = `world::common::Mb`), `EUPS`,
//! `eState`, `scenes.energy` and the strip. Parity: `sc-energy-*`.
//! Runtime: up to 5 circuits in snapshot order, labels with a seam-safe fallback; up to 5 UPS.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::energy_hist::EnergyHist;
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{p, Rgb};
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct EnergyCircuit {
    /// Label candidates, longest first (REF `lab`); a `"<first> <w>"` form is tried before them.
    pub labels: Vec<String>,
    pub w: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnergyUps {
    /// Up to 5 characters.
    pub name: String,
    /// Load %, drives the small bar (REF `EUPS[i][1]`).
    pub load_pct: f64,
    /// Charge 0..1 (REF 1.0 unless on battery).
    pub charge: f64,
    pub on_battery: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnergyView {
    pub total_w: f64,
    pub circuits: Vec<EnergyCircuit>,
    pub ups: Vec<EnergyUps>,
    /// 48 half-hour values, oldest first (REF `CHART` + 750, last = total).
    pub chart: Vec<f64>,
    /// Any UPS on battery: outage mode (dimmed bar, `ON BATTERY` text).
    pub outage: bool,
    /// Second outage line (REF `SH 24M  SRV 9M`), built from `runtime_min`.
    pub outage_line: String,
}

impl EnergyView {
    /// REF demo: `mode` is `normal`, `peak` or `outage`.
    pub fn from_ref(mode: &str) -> Self {
        // TODO(B): REF eState/ESEG/EUPS/CHART.
        let _ = mode;
        EnergyView {
            total_w: 0.0,
            circuits: Vec::new(),
            ups: Vec::new(),
            chart: vec![0.0; 48],
            outage: mode == "outage",
            outage_line: String::new(),
        }
    }

    /// Runtime view; `hist.series(house_w)` feeds the sparkline. `None` without a fresh energy block.
    pub fn from_data(d: &LwData, now: Instant, hist: &EnergyHist) -> Option<Self> {
        // TODO(B): circuits[..5] in snapshot order, colours from ESEG by index, ups[..5],
        // outage = on_battery_any or any ups.on_battery.
        let e = d.energy(now)?;
        let w = e.house_w.unwrap_or(0.0);
        let mut v = Self::from_ref("normal");
        v.total_w = w;
        v.chart = hist.series(w);
        v.outage =
            e.on_battery_any == Some(true) || e.ups.iter().any(|u| u.on_battery == Some(true));
        Some(v)
    }
}

pub struct EnergyScene {
    pub view: EnergyView,
    t: f64,
}

impl EnergyScene {
    pub fn new(view: EnergyView) -> Self {
        EnergyScene { view, t: 0.0 }
    }
}

/// TODO(B): REF `scenes.energy.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &EnergyView) {
    let _ = (cv, t, v);
}

/// TODO(B): REF `scenes.energy.strip` (comets; outage: blink).
pub fn strip(t: f64, v: &EnergyView) -> Vec<Rgb> {
    let _ = (t, v);
    strip_color(p::OK, 0.3)
}

impl Scene for EnergyScene {
    fn id(&self) -> &'static str {
        "energy"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(self.t, &self.view)
    }
}
