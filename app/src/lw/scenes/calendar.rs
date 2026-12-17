//! S3 calendar scene (REF L2321-2347). Countdown and urgency are computed on the device.
//! TODO(A): port `scenes.calendar` (page, marquee x 66..125, urgency colours) and the strip.
//! Parity: `sc-calendar-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{parse_event_time, LwData};
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{p, Rgb};
use crate::lw::gfx::font::ClockCfg;
use crate::lw::Wall;
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

#[derive(Clone, Debug)]
pub struct CalendarView {
    /// Whole minutes until the start; <= 0 means NOW (REF default 42).
    pub mins: i32,
    /// Marquee line 1 (event title).
    pub title: String,
    /// Marquee line 2 (the following event's title, or empty).
    pub title2: String,
    /// Local start time, minutes of day (REF 14:30).
    pub start_min: i32,
    /// Page header: 0 = Sunday.
    pub weekday: u8,
    pub day: u8,
    /// 1..12.
    pub month: u8,
    /// Footer line (REF `ROOM 2 · NEXT`); runtime `NEXT` or `ALL DAY`.
    pub tail: String,
    pub clk: ClockCfg,
}

impl CalendarView {
    /// REF demo (Thu 17 Dec, "Design review", 14:30) with `mins` minutes to go.
    pub fn from_ref(mins: i32) -> Self {
        // TODO(A): confirm against REF literals.
        CalendarView {
            mins,
            title: "Design review".into(),
            title2: "with Priya and the platform team".into(),
            start_min: 14 * 60 + 30,
            weekday: 4,
            day: 17,
            month: 12,
            tail: "ROOM 2 \u{b7} NEXT".into(),
            clk: ClockCfg::default(),
        }
    }

    /// Runtime view from `calendar.events[..3]`: the first event not yet ended (all-day events show
    /// `ALL DAY`, countdown 0 style per REF). `None` when the block is missing or has no event.
    pub fn from_data(d: &LwData, now: Instant, wall: &Wall) -> Option<Self> {
        // TODO(A): mins = ceil((start - wall.utc_s) / 60); local start via wall.local offset; urgency
        // thresholds live in `render`. Keep titles as given (the marquee handles length).
        let c = d.calendar(now)?;
        let e = c
            .events
            .iter()
            .find(|e| parse_event_time(&e.end).is_none_or(|t| t as f64 > wall.utc_s))?;
        let start = parse_event_time(&e.start).unwrap_or(0) as f64;
        let mut v = Self::from_ref(((start - wall.utc_s) / 60.0).ceil() as i32);
        v.title = e.title.clone();
        v.title2 = String::new();
        Some(v)
    }
}

pub struct CalendarScene {
    pub view: CalendarView,
    t: f64,
}

impl CalendarScene {
    pub fn new(view: CalendarView) -> Self {
        CalendarScene { view, t: 0.0 }
    }
}

/// TODO(A): REF `scenes.calendar.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &CalendarView) {
    let _ = (cv, t, v);
}

/// TODO(A): REF `scenes.calendar.strip`.
pub fn strip(t: f64, v: &CalendarView) -> Vec<Rgb> {
    let _ = (t, v);
    strip_color(p::ACCENT, 0.5)
}

impl Scene for CalendarScene {
    fn id(&self) -> &'static str {
        "calendar"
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
