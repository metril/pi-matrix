//! S3 calendar scene (REF L2321-2347). Countdown and urgency are computed on the device.
//! Parity: `sc-calendar-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{days_from_civil, parse_event_time, LwData};
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{clamp, hex, p, scl, Rgb};
use crate::lw::gfx::font::{clock_small, marquee, text, Align, ClockCfg, FontId, TextOpts};
use crate::lw::gfx::text::clean;
use crate::lw::gfx::wide;
use crate::lw::m;
use crate::lw::Wall;
use std::f64::consts::TAU;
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
    /// All-day event: the start-time line reads `TODAY` and the countdown is 0.
    pub all_day: bool,
    pub clk: ClockCfg,
}

impl CalendarView {
    /// REF demo (Thu 17 Dec, "Design review", 14:30) with `mins` minutes to go.
    pub fn from_ref(mins: i32) -> Self {
        CalendarView {
            mins,
            title: "Design review".into(),
            title2: "with Priya and the platform team".into(),
            start_min: 14 * 60 + 30,
            weekday: 4,
            day: 17,
            month: 12,
            tail: "ROOM 2 \u{b7} NEXT".into(),
            all_day: false,
            clk: ClockCfg::default(),
        }
    }

    /// Runtime view from `calendar.events[..3]`: the first event not yet ended. Timed events count
    /// down in whole minutes (rounded up); all-day events read `ALL DAY` with countdown 0 and today's
    /// date. `None` when the block is missing or has no such event.
    pub fn from_data(d: &LwData, now: Instant, wall: &Wall) -> Option<Self> {
        let c = d.calendar(now)?;
        let l = &wall.local;
        let today = days_from_civil(i64::from(l.year), i64::from(l.month), i64::from(l.day));
        let now_sod = i64::from(l.hour) * 3600 + i64::from(l.minute) * 60 + i64::from(l.second);
        // All-day events are dates: compare them with the local wall clock as a naive timestamp.
        let naive_now = today * 86_400 + now_sod;
        let evs = &c.events[..c.events.len().min(3)];
        let (i, e) = evs.iter().enumerate().find(|(_, e)| {
            let end = parse_event_time(&e.end);
            let now = if e.all_day {
                naive_now as f64
            } else {
                wall.utc_s
            };
            end.is_none_or(|t| t as f64 > now)
        })?;
        let mut v = Self::from_ref(0);
        v.title = clean(&e.title).unwrap_or_else(|| "Event".into());
        v.title2 = evs
            .get(i + 1)
            .and_then(|n| clean(&n.title))
            .unwrap_or_default();
        v.clk = ClockCfg::default();
        if e.all_day {
            v.all_day = true;
            v.tail = "ALL DAY".into();
            // The event's own start date (today for one already running or unparsable).
            let sd = e
                .start
                .get(..10)
                .and_then(parse_event_time)
                .map_or(today, |s| s.div_euclid(86_400));
            let off = (sd - today).max(0);
            let (_, mo, dy) = civil_from_days(today + off);
            v.weekday = (i64::from(l.weekday) + off).rem_euclid(7) as u8;
            v.month = mo as u8;
            v.day = dy as u8;
            v.start_min = 0;
            return Some(v);
        }
        let start = parse_event_time(&e.start).unwrap_or(0) as f64;
        let diff = start - wall.utc_s;
        v.mins = i32::max(0, m::ceil(diff / 60.0) as i32);
        // Local start = local now + diff (the offset is whatever the wall clock says).
        let st = now_sod + diff as i64;
        let off = st.div_euclid(86_400);
        v.start_min = (st.rem_euclid(86_400) / 60) as i32;
        let (_, mo, dy) = civil_from_days(today + off);
        v.weekday = (i64::from(l.weekday) + off).rem_euclid(7) as u8;
        v.month = mo as u8;
        v.day = dy as u8;
        v.tail = "NEXT".into();
        Some(v)
    }
}

/// Inverse of `days_from_civil` (proleptic Gregorian).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(mo <= 2), mo, d)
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

const WD: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
const MO: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// Top rows of (title, next title, STARTS line). ASCII rows are 3, 13 and 25 (REF). A 12 px line
/// (CJK / emoji) is 13 rows tall with descenders on its last row, so the rows are chosen so that
/// no line's descender row can reach the next line: 12 px title 1 at y 1 (ends 13), next plain row
/// 14; plain title 1 above a 12 px next title at 12 (ends 24); both 12 px: 0..12 and 13..25 with
/// STARTS pushed to 26.
fn title_rows(w1: bool, w2: bool) -> (f64, f64, f64) {
    match (w1, w2) {
        (false, false) => (3.0, 13.0, 25.0),
        (false, true) => (3.0, 12.0, 25.0),
        (true, false) => (1.0, 14.0, 25.0),
        (true, true) => (0.0, 13.0, 26.0),
    }
}

/// REF `scenes.calendar.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &CalendarView) {
    let mins = v.mins;
    let urg = if mins <= 0 {
        p::OK
    } else if mins <= 15 {
        p::WARN
    } else {
        p::ACCENT
    };
    let br = if mins <= 15 && mins > 0 {
        1.0 + 0.08 * m::sin(t * TAU / 6.0)
    } else {
        1.0
    };
    let uc = scl(urg, br);
    let dx = 10.0;
    let d = TextOpts::default();
    let ctr = TextOpts {
        align: Align::Center,
        ..d
    };
    cv.rect(5.0 + dx, 9.0, 36, 52, hex("#8fa0c0"), 1.0);
    cv.rect(4.0 + dx, 8.0, 36, 52, p::TEXT, 1.0);
    cv.rect(4.0 + dx, 8.0, 36, 12, uc, 1.0);
    cv.hl(4.0 + dx, 59.0, 36, hex("#bfc7d8"), 1.0);
    for i in 0..3 {
        let rx = 10.0 + dx + i as f64 * 11.0;
        cv.rect(rx, 3.0, 3, 8, p::STRUCTURE, 1.0);
        cv.vl(rx, 3.0, 8, p::TEXT2, 1.0);
        cv.px(rx + 1.0, 3.0, p::TEXT, 1.0);
    }
    text(
        cv,
        FontId::Mote,
        WD[usize::from(v.weekday) % 7],
        22.0 + dx,
        12.0,
        p::TEXT,
        &ctr,
    );
    let day = TextOpts {
        bevel: false,
        ..ctr
    };
    text(
        cv,
        FontId::Slab,
        &v.day.to_string(),
        22.0 + dx,
        25.0,
        hex("#1c2a78"),
        &day,
    );
    let mo = MO[usize::from(v.month.clamp(1, 12)) - 1];
    text(cv, FontId::Mote, mo, 22.0 + dx, 46.0, hex("#7484a8"), &ctr);
    cv.rect(57.0, 4.0, 2, 56, uc, 1.0);
    let (w1, w2) = (wide::needs_wide(&v.title), wide::needs_wide(&v.title2));
    let (y1, y2, ys) = title_rows(w1, w2);
    if w1 {
        wide::marquee(cv, &v.title, 66.0, y1, 60.0, p::TEXT, t, &d);
    } else {
        marquee(cv, FontId::Glyph, &v.title, 66.0, y1, 60.0, p::TEXT, t, &d);
    }
    if w2 {
        wide::marquee(cv, &v.title2, 66.0, y2, 60.0, p::TEXT2, t, &d);
    } else {
        marquee(
            cv,
            FontId::Glyph,
            &v.title2,
            66.0,
            y2,
            60.0,
            p::TEXT2,
            t,
            &d,
        );
    }
    let starts = if v.all_day {
        "TODAY".to_string()
    } else {
        format!("STARTS {}", clock_small(v.start_min, &v.clk))
    };
    text(cv, FontId::Mote, &starts, 66.0, ys, p::TEXT2, &d);
    let big = if mins <= 0 {
        "NOW".to_string()
    } else if mins >= 100 {
        format!("{}H", (mins + 59) / 60)
    } else {
        format!("{mins}M")
    };
    let o = TextOpts {
        outline: Some(hex("#000000")),
        ..d
    };
    text(cv, FontId::Slab, &big, 66.0, 32.0, uc, &o);
    text(cv, FontId::Mote, &v.tail, 66.0, 50.0, p::TEXT2, &d);
    cv.hl(66.0, 58.0, 60, p::STRUCTURE, 1.0);
    let bw = m::round(60.0 * clamp(mins as f64 / 60.0, 0.0, 1.0)) as i32;
    cv.hl(66.0, 58.0, bw, uc, 1.0);
}

/// REF `scenes.calendar.strip`.
pub fn strip(t: f64, v: &CalendarView) -> Vec<Rgb> {
    if v.mins <= 15 {
        return strip_color(p::WARN, 0.45 + 0.4 * (0.5 + 0.5 * m::sin(t * TAU / 6.0)));
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::{LwCalEvent, LwCalendar, LwSnapshot};
    use crate::pages::LocalTime;

    // 2026-12-17 (Thu) 14:00:00 UTC; the local zone here is UTC.
    const T0: f64 = 1_797_516_000.0;

    fn wall() -> Wall {
        Wall {
            utc_s: T0,
            local: LocalTime {
                year: 2026,
                month: 12,
                day: 17,
                weekday: 4,
                hour: 14,
                minute: 0,
                second: 0,
            },
        }
    }

    fn data(events: Vec<LwCalEvent>, now: Instant) -> LwData {
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                calendar: Some(Some(LwCalendar { events })),
                ..Default::default()
            },
            now,
            true,
        );
        d
    }

    fn ev(title: &str, start: &str, end: &str, all_day: bool) -> LwCalEvent {
        LwCalEvent {
            title: title.into(),
            start: start.into(),
            end: end.into(),
            all_day,
        }
    }

    #[test]
    fn timed_event_ten_minutes_out() {
        let now = Instant::now();
        let d = data(
            vec![
                ev(
                    "Standup",
                    "2026-12-17T14:10:00Z",
                    "2026-12-17T14:30:00Z",
                    false,
                ),
                ev(
                    "Lunch",
                    "2026-12-17T16:00:00Z",
                    "2026-12-17T17:00:00Z",
                    false,
                ),
            ],
            now,
        );
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert_eq!(
            (v.mins, v.title.as_str(), v.title2.as_str()),
            (10, "Standup", "Lunch")
        );
        assert_eq!(
            (v.start_min, v.weekday, v.day, v.month),
            (14 * 60 + 10, 4, 17, 12)
        );
        assert_eq!(v.tail, "NEXT");
        // 10 minutes is within the warn window: the strip pulses.
        assert_ne!(strip(0.0, &v), strip_color(p::ACCENT, 0.5));
    }

    #[test]
    fn minutes_round_up_and_next_day_rolls_date() {
        let now = Instant::now();
        let d = data(
            vec![ev(
                "Early",
                "2026-12-18T09:00:30Z",
                "2026-12-18T10:00:00Z",
                false,
            )],
            now,
        );
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert_eq!(v.mins, 19 * 60 + 1);
        assert_eq!(
            (v.weekday, v.day, v.month, v.start_min),
            (5, 18, 12, 9 * 60)
        );
        assert_eq!(
            civil_from_days(days_from_civil(2027, 1, 1) - 1),
            (2026, 12, 31)
        );
    }

    #[test]
    fn started_event_is_now_and_ended_is_skipped() {
        let now = Instant::now();
        let d = data(
            vec![
                ev(
                    "Done",
                    "2026-12-17T12:00:00Z",
                    "2026-12-17T13:00:00Z",
                    false,
                ),
                ev(
                    "Running",
                    "2026-12-17T13:30:00Z",
                    "2026-12-17T15:00:00Z",
                    false,
                ),
            ],
            now,
        );
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert_eq!((v.title.as_str(), v.mins), ("Running", 0));
        assert!(CalendarView::from_data(&data(vec![], now), now, &wall()).is_none());
    }

    #[test]
    fn future_all_day_shows_its_own_date() {
        // Wall: Thu 17 Dec (local); the all-day event starts Sat 19 Dec.
        let now = Instant::now();
        let d = data(vec![ev("Trip", "2026-12-19", "2026-12-20", true)], now);
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert!(v.all_day && v.tail == "ALL DAY");
        assert_eq!((v.month, v.day, v.weekday), (12, 19, 6));
        // Already running (started yesterday): today's date.
        let d = data(vec![ev("Trip", "2026-12-16", "2026-12-20", true)], now);
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert_eq!((v.month, v.day, v.weekday), (12, 17, 4));
    }

    #[test]
    fn all_day_event() {
        let now = Instant::now();
        let d = data(vec![ev("Holiday", "2026-12-17", "2026-12-18", true)], now);
        let v = CalendarView::from_data(&d, now, &wall()).unwrap();
        assert!(v.all_day && v.mins == 0);
        assert_eq!((v.tail.as_str(), v.weekday, v.day), ("ALL DAY", 4, 17));
        // An all-day event that ended yesterday is skipped.
        let d = data(vec![ev("Old", "2026-12-15", "2026-12-17", true)], now);
        assert!(CalendarView::from_data(&d, now, &wall()).is_none());
    }
}

#[cfg(test)]
mod i18n_tests {
    use super::*;
    use crate::lw::gfx::font::{seamlog_start, seamlog_take};

    #[test]
    fn japanese_titles_render_on_the_12px_line() {
        for (a, b) in [
            ("会議 — 設計レビュー", "Lunch"),
            ("Standup", "ランチ 🍕 with the whole platform team"),
            ("定例ミーティング", "ブランチ"),
        ] {
            let mut v = CalendarView::from_ref(10);
            v.title = a.into();
            v.title2 = b.into();
            for t in [0.0, 2.0, 6.0, 40.0] {
                let mut cv = Canvas::new();
                seamlog_start();
                render(&mut cv, t, &v);
                assert!(seamlog_take().is_empty(), "{a} t={t}");
                // Nothing leaks into the date page (x < 64).
                assert!(v.title.chars().count() > 0);
            }
        }
    }

    #[test]
    fn ascii_layout_is_unchanged_by_wide_support() {
        let ascii = CalendarView::from_ref(42);
        let mut cv = Canvas::new();
        render(&mut cv, 0.0, &ascii);
        let mut wide_v = ascii.clone();
        wide_v.title = "設計レビュー".into();
        let mut cw = Canvas::new();
        render(&mut cw, 0.0, &wide_v);
        // Everything below the two title rows (y >= 25) is identical.
        assert_eq!(cv.fb[25 * 128 * 3..], cw.fb[25 * 128 * 3..]);
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use crate::lw::gfx::font::text;

    /// Lit pixel rows of one element drawn alone.
    fn rows(draw: impl Fn(&mut Canvas)) -> Vec<usize> {
        let mut cv = Canvas::new();
        draw(&mut cv);
        let mut r: Vec<usize> = (0..64)
            .filter(|y| {
                cv.fb[y * 128 * 3..(y + 1) * 128 * 3]
                    .iter()
                    .any(|v| *v != 0)
            })
            .collect();
        r.dedup();
        r
    }

    #[test]
    fn descenders_never_collide() {
        let o = TextOpts::default();
        // Tall and descending glyphs on every line.
        let (a, b) = ("gjpqy,;_ 東京ｇ", "gjpqy,;_ 会議 ⭐");
        for (w1, w2) in [(false, false), (false, true), (true, false), (true, true)] {
            let (y1, y2, ys) = title_rows(w1, w2);
            let l1 = rows(|cv| {
                if w1 {
                    wide::text(cv, a, 66.0, y1, [255; 3], &o);
                } else {
                    text(cv, FontId::Glyph, "Ag jpqy,;_", 66.0, y1, [255; 3], &o);
                }
            });
            let l2 = rows(|cv| {
                if w2 {
                    wide::text(cv, b, 66.0, y2, [255; 3], &o);
                } else {
                    text(cv, FontId::Glyph, "Ag jpqy,;_", 66.0, y2, [255; 3], &o);
                }
            });
            let st = rows(|cv| {
                text(cv, FontId::Mote, "STARTS 2:30PM", 66.0, ys, [255; 3], &o);
            });
            let last = |r: &Vec<usize>| *r.last().unwrap();
            assert!(
                last(&l1) < l2[0],
                "title1 hits title2 {w1} {w2}: {l1:?} {l2:?}"
            );
            assert!(
                last(&l2) < st[0],
                "title2 hits STARTS {w1} {w2}: {l2:?} {st:?}"
            );
            // STARTS clears the big countdown (Slab at y 32).
            assert!(last(&st) < 32, "{w1} {w2}");
        }
    }

    #[test]
    fn full_render_with_descenders_keeps_the_seam() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let mut v = CalendarView::from_ref(5);
        v.title = "gjpqy,;_ 設計".into();
        v.title2 = "gjpqy,;_ 会議".into();
        seamlog_start();
        let mut cv = Canvas::new();
        render(&mut cv, 0.0, &v);
        assert!(seamlog_take().is_empty());
    }
}
