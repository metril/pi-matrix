//! S5 dryer scene: single, split with the washer, and the 16 s dissolve between them (REF L2660-2720).
//! TODO(A): port `typicalBar`, `dryerSingle`, `dryerSplit`, `scenes.dryer` (dissolve via `Canvas::render_to`
//! into the two preallocated buffers below) and the strip. Parity: `sc-dryer-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::gfx::canvas::{strip_color, Canvas, H, W};
use crate::lw::gfx::color::{p, Rgb};
use crate::lw::gfx::font::ClockCfg;
use crate::lw::scenes::washer::WasherView;
use crate::lw::Wall;
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 3;

/// REF `c.s.view`: `single`, `split`, or absent (16 s cycle: single 8 s, split 8 s, 0.5 s dissolves).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DryerMode {
    Auto,
    Single,
    Split,
}

#[derive(Clone, Debug)]
pub struct DryerView {
    pub mode: DryerMode,
    /// Dryer minutes elapsed at scene time 0; the scene adds `floor(t / 60)` (REF: 38).
    pub el0_min: f64,
    /// Typical run, minutes (setting `dryer_typical_min`; REF: 60).
    pub typical_min: f64,
    /// Washer shown on the split view's left half (REF: autosoak30 at 20 min).
    pub washer: Option<WasherView>,
    pub clk: ClockCfg,
}

impl DryerView {
    /// REF demo: `view` is `"single"`, `"split"` or `None`.
    pub fn from_ref(view: Option<&str>) -> Self {
        // TODO(A): REF constants (el 38, typical 60, washer autosoak30 el 20 finish 20:15).
        DryerView {
            mode: match view {
                Some("single") => DryerMode::Single,
                Some("split") => DryerMode::Split,
                _ => DryerMode::Auto,
            },
            el0_min: 38.0,
            typical_min: 60.0,
            washer: Some(WasherView::from_ref("autosoak30", 20.0, true, false, 0.0)),
            clk: ClockCfg::default(),
        }
    }

    /// Runtime view. `None` unless the dryer block is fresh and `running`. Elapsed comes from
    /// `dryer.since` (unknown `since`: 0). `washer` is the live washer view, if the washer scene is
    /// active; it selects `Split`, otherwise `Single`.
    pub fn from_data(
        d: &LwData,
        now: Instant,
        wall: &Wall,
        typical_min: u32,
        washer: Option<WasherView>,
    ) -> Option<Self> {
        // TODO(A): elapsed = (wall.utc_s - parse_rfc3339(since)) / 60, clamp >= 0.
        let dr = d.dryer(now)?;
        if dr.running != Some(true) {
            return None;
        }
        let _ = wall;
        Some(DryerView {
            mode: if washer.is_some() {
                DryerMode::Split
            } else {
                DryerMode::Single
            },
            el0_min: 0.0,
            typical_min: f64::from(typical_min),
            washer,
            clk: ClockCfg::default(),
        })
    }
}

pub struct DryerScene {
    pub view: DryerView,
    t: f64,
    /// Dissolve buffers, allocated once (W*H*3 each).
    a: Vec<u8>,
    b: Vec<u8>,
}

impl DryerScene {
    pub fn new(view: DryerView) -> Self {
        DryerScene {
            view,
            t: 0.0,
            a: vec![0; W * H * 3],
            b: vec![0; W * H * 3],
        }
    }
}

/// TODO(A): REF `scenes.dryer.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &DryerView, a: &mut Vec<u8>, b: &mut Vec<u8>) {
    let _ = (cv, t, v, a, b);
}

/// TODO(A): REF `scenes.dryer.strip`.
pub fn strip(t: f64, v: &DryerView) -> Vec<Rgb> {
    let _ = (t, v);
    strip_color(p::DUSK1, 0.3)
}

impl Scene for DryerScene {
    fn id(&self) -> &'static str {
        "dryer"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        render(cv, c.t, &self.view, &mut self.a, &mut self.b);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(self.t, &self.view)
    }
}
