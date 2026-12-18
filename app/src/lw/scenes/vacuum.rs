//! S7 vacuum (REF `scenes.vacuum`): a serpentine coverage map on the left (graphics, it may cross
//! the panel seam), the battery, cleaned area, state and time on the right. The map's coverage
//! follows `progress_pct`; without it the demo sweep animates. The state word and the room or
//! error line scroll in a 33 px window (never truncated). Parity: `vacuum-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{LwData, LwVacuum};
use crate::lw::gfx::canvas::{strip_fill, Canvas};
use crate::lw::gfx::color::{clamp, hex, p, scl, Rgb};
use crate::lw::gfx::font::{marquee, text, FontId, TextOpts};
use crate::lw::gfx::text::clean;
use crate::lw::gfx::tween::tri;
use crate::lw::m;
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 12;
/// Right column and its width.
const TX: f64 = 92.0;
const TW: f64 = 33.0;
const LN: i32 = 10;
const LW: i32 = 76;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VacState {
    Cleaning,
    Returning,
    Docked,
    Idle,
    Paused,
    Error,
}

impl VacState {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "cleaning" => Self::Cleaning,
            "returning" => Self::Returning,
            "docked" => Self::Docked,
            "idle" => Self::Idle,
            "paused" => Self::Paused,
            "error" => Self::Error,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VacActivity {
    Charging,
    Emptying,
    WashingMop,
    GoingWash,
    Segment,
}

impl VacActivity {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "charging" => Self::Charging,
            "emptying" => Self::Emptying,
            "washing_mop" => Self::WashingMop,
            "going_wash" => Self::GoingWash,
            "segment" => Self::Segment,
            _ => return None,
        })
    }

    /// Dock work: the robot is being emptied or its mop washed.
    pub fn dock_work(self) -> bool {
        matches!(self, Self::Emptying | Self::WashingMop | Self::GoingWash)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VacuumView {
    pub state: VacState,
    pub activity: Option<VacActivity>,
    /// 0..=100; `None` shows a dash.
    pub battery_pct: Option<f64>,
    pub area_m2: Option<f64>,
    pub clean_min: Option<f64>,
    /// Coverage 0..=100; `None` animates the sweep.
    pub progress_pct: Option<f64>,
    pub room: String,
    pub error: String,
}

impl VacuumView {
    /// A cleaning run at `progress` percent.
    pub fn demo() -> Self {
        VacuumView {
            state: VacState::Cleaning,
            activity: Some(VacActivity::Segment),
            battery_pct: Some(76.0),
            area_m2: Some(18.0),
            clean_min: Some(26.0),
            progress_pct: Some(58.0),
            room: "Kitchen".into(),
            error: String::new(),
        }
    }

    /// REF scenario `state` (`state`, `activity`, `battery`, `area`, `min`, `progress`, `room`,
    /// `error`): parity and the simulator. Missing numbers read as unknown.
    pub fn from_state(v: &serde_json::Value) -> Option<Self> {
        Some(VacuumView {
            state: VacState::parse(v["state"].as_str()?)?,
            activity: v["activity"].as_str().and_then(VacActivity::parse),
            battery_pct: v["battery"].as_f64(),
            area_m2: v["area"].as_f64(),
            clean_min: v["min"].as_f64(),
            progress_pct: v["progress"].as_f64(),
            room: v["room"].as_str().unwrap_or("").into(),
            error: v["error"].as_str().unwrap_or("").into(),
        })
    }

    /// Whether the scheduler shows the scene: the robot is out cleaning (or paused, or in error),
    /// or its dock is emptying the bin or washing the mop. Docked and charging alone do not count.
    pub fn active(&self) -> bool {
        !matches!(self.state, VacState::Docked | VacState::Idle)
            || self.activity.is_some_and(VacActivity::dock_work)
    }

    /// The `vacuum` block as a view; `None` when it is missing, expired or has no known state.
    pub fn from_data(d: &LwData, now: Instant) -> Option<Self> {
        Self::from_block(d.vacuum(now)?)
    }

    fn from_block(v: &LwVacuum) -> Option<Self> {
        let state = VacState::parse(v.state.as_deref()?)?;
        Some(VacuumView {
            state,
            activity: v.activity.as_deref().and_then(VacActivity::parse),
            battery_pct: v.battery_pct,
            area_m2: v.area_m2,
            clean_min: v.clean_min,
            progress_pct: v.progress_pct,
            room: v.room.as_deref().and_then(clean).unwrap_or_default(),
            error: v.error.as_deref().and_then(clean).unwrap_or_default(),
        })
    }
}

/// State word and its colour.
fn word(v: &VacuumView) -> (&'static str, Rgb) {
    use VacActivity as A;
    if v.state == VacState::Error || !v.error.is_empty() {
        return ("ERROR", p::WARN);
    }
    match (v.activity, v.state) {
        (Some(A::Emptying), _) => ("EMPTYING", p::ACCENT),
        (Some(A::WashingMop | A::GoingWash), _) => ("MOP WASH", p::ACCENT),
        (_, VacState::Returning) => ("RETURNING", p::WARN),
        (_, VacState::Cleaning) => ("CLEANING", p::OK),
        (_, VacState::Paused) => ("PAUSED", p::WARN),
        (Some(A::Charging), _) => ("CHARGING", p::TEXT2),
        (_, VacState::Docked) => ("DOCKED", p::TEXT2),
        _ => ("IDLE", p::TEXT2),
    }
}

const ROBOT: [&str; 6] = [".gggg.", "gggggg", "gg##gg", "gggggg", "gggggg", ".gggg."];

pub fn render(cv: &mut Canvas, t: f64, v: &VacuumView) {
    let ph = t % 30.0;
    let ap = 0.12 + 0.78 * (ph / 25.0);
    let anim = if ph >= 25.0 { 0.9 } else { ap };
    let tot = f64::from(LN * (LW + 6));
    let p_cov = match v.progress_pct {
        Some(x) => clamp(x / 100.0, 0.0, 1.0),
        None => match v.state {
            VacState::Cleaning => anim,
            VacState::Returning => 0.9,
            _ => 0.0,
        },
    };
    let dock = v.state == VacState::Returning;
    let edge = hex("#8fa0c0");
    cv.rect(0.0, 0.0, 88, 64, p::STRUCTURE, 1.0);
    cv.rect(0.0, 0.0, 88, 1, edge, 0.5);
    cv.vl(0.0, 0.0, 64, edge, 0.5);
    cv.vl(87.0, 0.0, 64, edge, 0.5);
    cv.hl(0.0, 63.0, 88, edge, 0.5);
    let len = p_cov * tot;
    let (mut rx, mut ry) = (6.0, 5.0);
    for i in 0..LN {
        let yc = f64::from(5 + 6 * i);
        let lane = f64::from(i * (LW + 6));
        let cov = clamp(len - lane, 0.0, f64::from(LW));
        let x0 = if i % 2 == 0 {
            6.0
        } else {
            6.0 + f64::from(LW) - cov
        };
        if cov > 0.0 {
            let dx = if i % 2 == 0 { 0.0 } else { 3.0 };
            cv.rect(
                x0 - 3.0 + dx,
                yc - 2.0,
                m::ceil(cov + 3.0) as i32,
                6,
                hex("#3c4a6e"),
                1.0,
            );
        }
        if len >= lane && len < f64::from((i + 1) * (LW + 6)) {
            let w = len - lane;
            if w <= f64::from(LW) {
                rx = if i % 2 == 0 {
                    6.0 + w
                } else {
                    6.0 + f64::from(LW) - w
                };
                ry = yc;
            } else {
                rx = if i % 2 == 0 { 6.0 + f64::from(LW) } else { 6.0 };
                ry = yc + (w - f64::from(LW));
            }
        }
    }
    cv.rect(60.0, 1.0, 26, 7, hex("#1f5566"), 1.0);
    cv.rect(61.0, 2.0, 24, 3, hex("#2a6a80"), 1.0);
    cv.rect(64.0, 52.0, 18, 9, hex("#1f5566"), 1.0);
    cv.rect(65.0, 53.0, 16, 7, hex("#2a6a80"), 1.0);
    cv.rect(2.0, 28.0, 6, 12, hex("#1f5566"), 1.0);
    cv.rect(1.0, 56.0, 8, 7, p::OK, 0.85);
    for (x, y) in [(4.0, 58.0), (5.0, 59.0), (4.0, 60.0)] {
        cv.px(x, y, hex("#000000"), 1.0);
    }
    if v.state == VacState::Docked {
        (rx, ry) = (5.0, 59.0);
    }
    if dock {
        let (ax, ay) = (m::floor(rx), m::floor(ry));
        let tq = m::floor(t * 8.0) as i64;
        let mut sx = ax;
        while sx > 5.0 {
            if (sx as i64 + tq) % 3 == 0 {
                cv.px(sx, ay + 4.0, p::TEXT, 1.0);
            }
            sx -= 1.0;
        }
        let mut sy = ay + 4.0;
        while sy < 58.0 {
            if (sy as i64 + tq) % 3 == 0 {
                cv.px(6.0, sy, p::TEXT, 1.0);
            }
            sy += 1.0;
        }
    }
    let rt = (m::floor(t * 8.0) as i64) % 2;
    cv.sprite(
        &ROBOT,
        &[
            ('g', p::TEXT),
            (
                '#',
                if rt != 0 {
                    hex("#3b82f6")
                } else {
                    hex("#6fb4ff")
                },
            ),
        ],
        m::round(rx) - 3.0,
        m::round(ry) - 3.0,
        false,
        1.0,
    );
    let bat = v.battery_pct.map(|b| clamp(b / 100.0, 0.0, 1.0));
    let seg = bat.map_or(0, |b| m::ceil(b * 5.0) as i32);
    let bc = if seg >= 3 { p::OK } else { p::WARN };
    cv.rect(92.0, 4.0, 22, 10, edge, 1.0);
    cv.rect(93.0, 5.0, 20, 8, hex("#14203a"), 1.0);
    cv.rect(114.0, 7.0, 2, 4, edge, 1.0);
    for i in 0..5 {
        if i < seg {
            cv.rect(f64::from(94 + i * 4), 6.0, 3, 6, bc, 1.0);
        }
    }
    let o = TextOpts::default();
    let bl = bat.map_or_else(
        || "--".into(),
        |b| format!("{}%", m::round(b * 100.0) as i64),
    );
    text(
        cv,
        FontId::Mote,
        &format!("BAT {bl}"),
        TX,
        17.0,
        p::TEXT2,
        &o,
    );
    let area = v.area_m2.map(|a| f64::min(999.0, m::round(a)) as i64);
    // Three digits start at x 89 so the unit still fits on the panel.
    let ax0 = if area.is_some_and(|a| a >= 100) {
        89.0
    } else {
        TX
    };
    let ao = TextOpts {
        outline: Some(hex("#000000")),
        ..TextOpts::default()
    };
    let a_txt = area.map_or_else(|| "--".into(), |a| a.to_string());
    let wd = text(cv, FontId::Slab, &a_txt, ax0, 25.0, p::TEXT, &ao) as f64;
    let tight = ax0 < TX;
    let (mx, sx) = if tight { (1.0, 7.0) } else { (2.0, 9.0) };
    text(cv, FontId::Glyph, "m", ax0 + wd + mx, 33.0, p::TEXT2, &o);
    text(cv, FontId::Mote, "2", ax0 + wd + sx, 33.0, p::TEXT2, &o);
    let (w, wc) = word(v);
    marquee(cv, FontId::Mote, w, TX, 44.0, TW, wc, t, &o);
    let mm = v.clean_min.map(|x| m::floor(x).clamp(0.0, 5999.0) as i64);
    let clean_txt = mm.map_or_else(|| "-:--".into(), |x| format!("{}:{:02}", x / 60, x % 60));
    text(cv, FontId::Mote, &clean_txt, TX, 51.0, p::TEXT2, &o);
    if !v.error.is_empty() {
        marquee(cv, FontId::Mote, &v.error, TX, 58.0, TW, p::WARN, t, &o);
    } else if !v.room.is_empty() {
        marquee(cv, FontId::Mote, &v.room, TX, 58.0, TW, p::TEXT2, t, &o);
    }
}

pub fn strip(t: f64, v: &VacuumView) -> Vec<Rgb> {
    let col = if v.state == VacState::Error || !v.error.is_empty() {
        p::WARN
    } else {
        p::OK
    };
    let pos = tri(t / 4.0) * (crate::lw::gfx::canvas::STRIPN - 1) as f64;
    strip_fill(move |i, _| {
        let d = (i as f64 - pos).abs();
        if d < 3.0 {
            scl(col, 1.0 - d / 3.0)
        } else {
            scl(col, 0.05)
        }
    })
}

pub struct VacuumScene {
    pub view: VacuumView,
    t: f64,
}

impl VacuumScene {
    pub fn new(view: VacuumView) -> Self {
        VacuumScene { view, t: 0.0 }
    }
}

impl Scene for VacuumScene {
    fn id(&self) -> &'static str {
        "vacuum"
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::LwSnapshot;
    use crate::lw::gfx::font::measure;

    fn view(state: &str, act: Option<&str>) -> Option<VacuumView> {
        let now = Instant::now();
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                vacuum: Some(Some(LwVacuum {
                    state: Some(state.into()),
                    activity: act.map(String::from),
                    room: Some("Kitchen".into()),
                    ..Default::default()
                })),
                ..Default::default()
            },
            now,
            true,
        );
        VacuumView::from_data(&d, now)
    }

    #[test]
    fn words_and_activity() {
        let w = |s, a| word(&view(s, a).unwrap()).0;
        assert_eq!(w("cleaning", Some("segment")), "CLEANING");
        assert_eq!(w("returning", None), "RETURNING");
        assert_eq!(w("docked", Some("emptying")), "EMPTYING");
        assert_eq!(w("docked", Some("washing_mop")), "MOP WASH");
        assert_eq!(w("docked", Some("charging")), "CHARGING");
        assert_eq!(w("error", None), "ERROR");
        assert!(view("lost", None).is_none());
        assert!(!view("docked", Some("charging")).unwrap().active());
        assert!(view("docked", Some("going_wash")).unwrap().active());
    }

    #[test]
    fn worst_case_text_fits_the_right_column() {
        // Three-digit area starts at x 89; the unit's `2` ends on the last column.
        let wd = measure(FontId::Slab, "999", 1);
        assert!(89 + wd + 7 + measure(FontId::Mote, "2", 1) <= 128);
        let wd = measure(FontId::Slab, "99", 1);
        assert!(92 + wd + 9 + measure(FontId::Mote, "2", 1) <= 128);
        for s in ["BAT 100%", "99:59"] {
            assert!(92 + measure(FontId::Mote, s, 1) <= 128, "{s}");
        }
    }
}
