//! Page renderers: draw a `PageKind` into a `Frame`. Pure; media comes from a cache only.

use crate::library::PageKind;
use crate::media::{Decoded, MediaStore};
use crate::models::Rgb;
use crate::render::{draw_text_in, Frame, PANEL_H, PANEL_W};
use embedded_graphics::{
    mono_font::{
        ascii::{FONT_10X20, FONT_6X10},
        MonoFont, MonoTextStyle,
    },
    pixelcolor::Rgb888,
    prelude::*,
    primitives::{Line, PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LocalTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    /// 0 = Sunday.
    pub weekday: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

extern "C" {
    fn tzset();
}

static LAST_TZSET: AtomicI64 = AtomicI64::new(0);

impl LocalTime {
    pub fn now() -> Self {
        // SAFETY (tzset may race between threads; harmless in glibc): time(NULL) is always valid; localtime_r writes only into our tm.
        unsafe {
            let t = libc::time(std::ptr::null_mut());
            let last = LAST_TZSET.load(Ordering::Relaxed);
            if last == 0 || (t as i64 - last).abs() >= 60 {
                LAST_TZSET.store(t as i64, Ordering::Relaxed);
                tzset();
            }
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&t, &mut tm).is_null() {
                libc::gmtime_r(&t, &mut tm);
            }
            Self {
                year: tm.tm_year + 1900,
                month: (tm.tm_mon + 1) as u8,
                day: tm.tm_mday as u8,
                weekday: tm.tm_wday as u8,
                hour: tm.tm_hour as u8,
                minute: tm.tm_min as u8,
                second: tm.tm_sec.min(59) as u8,
            }
        }
    }
}

pub trait MediaSource: Sync {
    fn get(&self, id: &str) -> Option<Arc<Decoded>>;
}

impl MediaSource for MediaStore {
    fn get(&self, id: &str) -> Option<Arc<Decoded>> {
        MediaStore::get(self, id)
    }
}

pub struct RenderCtx<'a> {
    pub media: &'a dyn MediaSource,
    pub now: LocalTime,
}

const ICON_BOX: (i32, i32, u32, u32) = (0, 16, 32, 32);
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

fn c888(c: Rgb) -> Rgb888 {
    Rgb888::new(c.r, c.g, c.b)
}

/// Draws `d` at `t_ms`, scaled to fit `rect` (x, y, w, h) keeping aspect, centred; alpha over black.
pub fn draw_media(
    d: &Decoded,
    t_ms: u64,
    rect: (i32, i32, u32, u32),
    nearest: bool,
    out: &mut Frame,
) {
    let img = d.frame_at(t_ms);
    let (sw, sh) = (img.width() as usize, img.height() as usize);
    let (rx, ry, rw, rh) = rect;
    if sw == 0 || sh == 0 || rw == 0 || rh == 0 {
        return;
    }
    let scale = (rw as f32 / sw as f32).min(rh as f32 / sh as f32);
    let dw = ((sw as f32 * scale).round() as i32).clamp(1, rw as i32);
    let dh = ((sh as f32 * scale).round() as i32).clamp(1, rh as i32);
    let (ox, oy) = (rx + (rw as i32 - dw) / 2, ry + (rh as i32 - dh) / 2);
    let raw = img.as_raw();
    let at = |x: usize, y: usize| -> [f32; 4] {
        let i = (y * sw + x) * 4;
        let a = f32::from(raw[i + 3]);
        [
            f32::from(raw[i]) * a / 255.0,
            f32::from(raw[i + 1]) * a / 255.0,
            f32::from(raw[i + 2]) * a / 255.0,
            a,
        ]
    };
    for dy in 0..dh {
        for dx in 0..dw {
            let (px, py) = (ox + dx, oy + dy);
            if !(0..PANEL_W as i32).contains(&px) || !(0..PANEL_H as i32).contains(&py) {
                continue;
            }
            let fx = (dx as f32 + 0.5) * sw as f32 / dw as f32;
            let fy = (dy as f32 + 0.5) * sh as f32 / dh as f32;
            let p = if nearest {
                at((fx as usize).min(sw - 1), (fy as usize).min(sh - 1))
            } else {
                let (gx, gy) = ((fx - 0.5).max(0.0), (fy - 0.5).max(0.0));
                let (x0, y0) = ((gx as usize).min(sw - 1), (gy as usize).min(sh - 1));
                let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
                let (tx, ty) = (gx - x0 as f32, gy - y0 as f32);
                let (a, b, c, e) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
                let mut m = [0.0; 4];
                for k in 0..4 {
                    let top = a[k] + (b[k] - a[k]) * tx;
                    let bot = c[k] + (e[k] - c[k]) * tx;
                    m[k] = top + (bot - top) * ty;
                }
                m
            };
            out.px[py as usize * PANEL_W + px as usize] =
                [p[0], p[1], p[2]].map(|v| v.round().clamp(0.0, 255.0) as u8);
        }
    }
}

/// Draws the icon (if set and decoded) and returns the text area `(x0, width)`.
fn icon_area(icon: Option<&str>, ctx: &RenderCtx, t_ms: u64, out: &mut Frame) -> (i32, i32) {
    let Some(id) = icon else {
        return (0, PANEL_W as i32);
    };
    if let Some(d) = ctx.media.get(id) {
        draw_media(&d, t_ms, ICON_BOX, true, out);
    }
    (32, PANEL_W as i32 - 32)
}

/// Draws `s` centred within `x0..x0 + w` at row `y`, clipped to the area.
fn put(out: &mut Frame, s: &str, font: &MonoFont, color: Rgb, area: (i32, i32), y: i32) {
    let (x0, w) = area;
    let tw = s.chars().count() as i32 * font.character_size.width as i32;
    let mut out = out.clipped(&Rectangle::new(
        Point::new(x0, 0),
        Size::new(w.max(0) as u32, PANEL_H as u32),
    ));
    let style = MonoTextStyle::new(font, c888(color));
    let _ = Text::with_baseline(
        s,
        Point::new(x0 + ((w - tw) / 2).max(0), y),
        style,
        Baseline::Top,
    )
    .draw(&mut out);
}

fn hline(out: &mut Frame, x: i32, y: i32, w: u32, c: Rgb888) {
    let _ = Rectangle::new(Point::new(x, y), Size::new(w, 1))
        .into_styled(PrimitiveStyle::with_fill(c))
        .draw(out);
}

pub fn render_page(k: &PageKind, ctx: &RenderCtx, t_ms: u64, out: &mut Frame) {
    out.px.fill([0; 3]);
    match k {
        PageKind::Text { text, color, icon } => {
            let (x0, w) = icon_area(icon.as_deref(), ctx, t_ms, out);
            draw_text_in(text, *color, t_ms, out, x0, w);
        }
        PageKind::Icon { icon, text, color } => {
            let (x0, w) = icon_area(Some(icon), ctx, t_ms, out);
            if let Some(t) = text {
                draw_text_in(t, *color, t_ms, out, x0, w);
            }
        }
        PageKind::Value {
            label,
            value,
            unit,
            color,
            icon,
        } => {
            let area = icon_area(icon.as_deref(), ctx, t_ms, out);
            put(out, label, &FONT_6X10, *color, area, 2);
            let v = if unit.is_empty() {
                value.clone()
            } else {
                format!("{value}{unit}")
            };
            put(out, &v, &FONT_10X20, *color, area, 22);
        }
        PageKind::Image { media } => {
            if let Some(d) = ctx.media.get(media) {
                draw_media(&d, t_ms, (0, 0, PANEL_W as u32, PANEL_H as u32), false, out);
            }
        }
        PageKind::Progress {
            label,
            percent,
            color,
            bar,
        } => {
            put(out, label, &FONT_6X10, *color, (0, PANEL_W as i32), 2);
            let b = c888(*bar);
            let _ = Rectangle::new(Point::new(4, 40), Size::new(120, 10))
                .into_styled(PrimitiveStyle::with_stroke(b, 1))
                .draw(out);
            let p = if percent.is_finite() {
                percent.clamp(0.0, 100.0)
            } else {
                0.0
            };
            let fill = (118.0 * p / 100.0).round() as u32;
            if fill > 0 {
                let _ = Rectangle::new(Point::new(5, 41), Size::new(fill, 8))
                    .into_styled(PrimitiveStyle::with_fill(b))
                    .draw(out);
            }
        }
        PageKind::Graph {
            label,
            points,
            color,
            min,
            max,
        } => {
            put(out, label, &FONT_6X10, *color, (0, PANEL_W as i32), 2);
            draw_graph(points, *min, *max, c888(*color), out);
        }
        PageKind::Clock {
            h24,
            seconds,
            date,
            color,
        } => {
            let n = &ctx.now;
            let h = if *h24 {
                n.hour
            } else {
                match n.hour % 12 {
                    0 => 12,
                    h => h,
                }
            };
            let mut s = if *h24 {
                format!("{h:02}:{:02}", n.minute)
            } else {
                format!("{h}:{:02}", n.minute)
            };
            if *seconds {
                s.push_str(&format!(":{:02}", n.second));
            }
            let all = (0, PANEL_W as i32);
            if *date {
                put(out, &s, &FONT_10X20, *color, all, 12);
                let d = format!(
                    "{} {} {}",
                    DAYS[usize::from(n.weekday) % 7],
                    n.day,
                    MONTHS[usize::from(n.month.max(1) - 1) % 12]
                );
                put(out, &d, &FONT_6X10, *color, all, 38);
            } else {
                put(out, &s, &FONT_10X20, *color, all, 22);
            }
        }
    }
}

fn draw_graph(points: &[f32], min: Option<f32>, max: Option<f32>, c: Rgb888, out: &mut Frame) {
    let pts: Vec<f32> = points
        .iter()
        .map(|v| if v.is_finite() { *v } else { 0.0 })
        .collect();
    if pts.is_empty() {
        return;
    }
    let dmin = pts.iter().copied().fold(f32::INFINITY, f32::min);
    let dmax = pts.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let lo = min.filter(|v| v.is_finite()).unwrap_or(dmin);
    let hi = max.filter(|v| v.is_finite()).unwrap_or(dmax);
    let (top, bot) = (14.0f32, 63.0f32);
    let y_of = |v: f32| -> i32 {
        if (hi - lo).abs() < f32::EPSILON {
            ((top + bot) / 2.0) as i32
        } else {
            (bot - (v.clamp(lo, hi) - lo) / (hi - lo) * (bot - top)).round() as i32
        }
    };
    let n = pts.len();
    let xy = |i: usize| -> Point {
        let x = if n == 1 {
            0
        } else {
            i * (PANEL_W - 1) / (n - 1)
        };
        Point::new(x as i32, y_of(pts[i]))
    };
    if n == 1 {
        hline(out, 0, xy(0).y, PANEL_W as u32, c);
        return;
    }
    for i in 1..n {
        let _ = Line::new(xy(i - 1), xy(i))
            .into_styled(PrimitiveStyle::with_stroke(c, 1))
            .draw(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::collections::HashMap;

    const W: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };

    struct Fake(HashMap<String, Arc<Decoded>>);
    impl MediaSource for Fake {
        fn get(&self, id: &str) -> Option<Arc<Decoded>> {
            self.0.get(id).cloned()
        }
    }

    fn solid(w: u32, h: u32, c: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba(c))
    }

    fn dec(frames: Vec<(RgbaImage, u32)>) -> Arc<Decoded> {
        let total_ms = frames.iter().map(|f| f.1).sum();
        Arc::new(Decoded { frames, total_ms })
    }

    fn t(h: u8, m: u8) -> LocalTime {
        LocalTime {
            year: 2026,
            month: 12,
            day: 15,
            weekday: 2,
            hour: h,
            minute: m,
            second: 7,
        }
    }

    fn draw(k: &PageKind, media: &Fake, now: LocalTime, t_ms: u64) -> Frame {
        let mut f = Frame::blank();
        render_page(k, &RenderCtx { media, now }, t_ms, &mut f);
        f
    }

    fn lit(f: &Frame, x: std::ops::Range<usize>, y: std::ops::Range<usize>) -> usize {
        y.flat_map(|y| x.clone().map(move |x| (x, y)))
            .filter(|(x, y)| f.px[y * PANEL_W + x] != [0; 3])
            .count()
    }

    fn none() -> Fake {
        Fake(HashMap::new())
    }

    fn clock(h24: bool) -> PageKind {
        PageKind::Clock {
            h24,
            seconds: false,
            date: true,
            color: W,
        }
    }

    #[test]
    fn clock_draws_fixed_time() {
        let m = none();
        let a = draw(&clock(true), &m, t(12, 34), 0);
        let b = draw(&clock(true), &m, t(12, 35), 0);
        assert_ne!(a, b);
        assert!(lit(&a, 0..128, 0..64) > 0);
        let h12 = draw(&clock(false), &m, t(13, 5), 0);
        let h24 = draw(&clock(true), &m, t(13, 5), 0);
        assert_ne!(h12, h24);
        // date line drawn below the time
        assert!(lit(&a, 0..128, 38..48) > 0);
    }

    #[test]
    fn value_and_unit_drawn() {
        let k = PageKind::Value {
            label: "Temp".into(),
            value: "21".into(),
            unit: "C".into(),
            color: W,
            icon: None,
        };
        let f = draw(&k, &none(), t(0, 0), 0);
        assert!(lit(&f, 0..128, 0..12) > 0);
        assert!(lit(&f, 0..128, 22..42) > 0);
        assert_eq!(lit(&f, 0..32, 16..48), 0);
    }

    #[test]
    fn progress_fill_proportional() {
        let cols = |p: f32| {
            let k = PageKind::Progress {
                label: "x".into(),
                percent: p,
                color: W,
                bar: Rgb { r: 0, g: 255, b: 0 },
            };
            let f = draw(&k, &none(), t(0, 0), 0);
            (5..123)
                .filter(|x| f.px[45 * PANEL_W + x] != [0; 3])
                .count()
        };
        assert_eq!(cols(0.0), 0);
        assert!(cols(50.0).abs_diff(59) <= 1);
        assert!(cols(100.0).abs_diff(118) <= 1);
        assert!(cols(f32::NAN) == 0 && cols(250.0) <= 118);
    }

    #[test]
    fn graph_flat_and_empty_no_panic() {
        let g = |points: Vec<f32>, min, max| PageKind::Graph {
            label: "g".into(),
            points,
            color: W,
            min,
            max,
        };
        let m = none();
        draw(&g(vec![], None, None), &m, t(0, 0), 0);
        draw(&g(vec![5.0], None, None), &m, t(0, 0), 0);
        let f = draw(&g(vec![3.0; 10], None, None), &m, t(0, 0), 0);
        assert!(lit(&f, 0..128, 38..39) > 100);
        let f = draw(
            &g(vec![0.0, 10.0, f32::NAN], Some(5.0), Some(5.0)),
            &m,
            t(0, 0),
            0,
        );
        assert!(lit(&f, 0..128, 14..64) > 0);
        let f = draw(&g(vec![0.0, 10.0], None, None), &m, t(0, 0), 0);
        assert!(lit(&f, 0..1, 63..64) == 1 && lit(&f, 127..128, 14..15) == 1);
    }

    #[test]
    fn image_centred_letterboxed() {
        let m = Fake(HashMap::from([(
            "i".into(),
            dec(vec![(solid(64, 64, [255, 0, 0, 255]), 100)]),
        )]));
        let f = draw(&PageKind::Image { media: "i".into() }, &m, t(0, 0), 0);
        assert_eq!(lit(&f, 0..32, 0..64), 0);
        assert_eq!(lit(&f, 96..128, 0..64), 0);
        assert_eq!(lit(&f, 32..96, 0..64), 64 * 64);
        assert_eq!(f.px[32], [255, 0, 0]);
    }

    #[test]
    fn gif_frame_changes_with_time() {
        let m = Fake(HashMap::from([(
            "g".into(),
            dec(vec![
                (solid(8, 8, [255, 0, 0, 255]), 100),
                (solid(8, 8, [0, 0, 255, 255]), 100),
            ]),
        )]));
        let k = PageKind::Image { media: "g".into() };
        assert_ne!(draw(&k, &m, t(0, 0), 0), draw(&k, &m, t(0, 0), 150));
    }

    #[test]
    fn missing_media_draws_rest() {
        let k = PageKind::Text {
            text: "Hi".into(),
            color: W,
            icon: Some("nope".into()),
        };
        let f = draw(&k, &none(), t(0, 0), 0);
        assert_eq!(lit(&f, 0..32, 0..64), 0);
        assert!(lit(&f, 32..128, 0..64) > 0);
        let img = PageKind::Image {
            media: "nope".into(),
        };
        assert_eq!(draw(&img, &none(), t(0, 0), 0), Frame::blank());
    }

    #[test]
    fn icon_scaled_into_box() {
        let m = Fake(HashMap::from([(
            "ic".into(),
            dec(vec![(solid(16, 16, [0, 255, 0, 255]), 100)]),
        )]));
        let k = PageKind::Icon {
            icon: "ic".into(),
            text: None,
            color: W,
        };
        let f = draw(&k, &m, t(0, 0), 0);
        assert_eq!(lit(&f, 0..32, 16..48), 32 * 32);
        assert_eq!(lit(&f, 0..128, 0..16), 0);
        assert_eq!(lit(&f, 32..128, 0..64), 0);
    }

    #[test]
    fn icon_upscale_is_nearest() {
        let mut img = solid(8, 8, [255, 0, 0, 255]);
        for y in 0..8 {
            for x in 4..8 {
                img.put_pixel(x, y, Rgba([0, 0, 255, 255]));
            }
        }
        let m = Fake(HashMap::from([("ic".into(), dec(vec![(img, 100)]))]));
        let k = PageKind::Icon {
            icon: "ic".into(),
            text: None,
            color: W,
        };
        let f = draw(&k, &m, t(0, 0), 0);
        let mut cols = std::collections::HashSet::new();
        for y in 16..48 {
            for x in 0..32 {
                cols.insert(f.px[y * PANEL_W + x]);
            }
        }
        assert_eq!(cols.len(), 2, "{cols:?}");
    }

    #[test]
    fn local_time_now_is_sane() {
        let n = LocalTime::now();
        assert!(n.year >= 2024 && (1..=12).contains(&n.month) && n.weekday < 7);
    }
}
