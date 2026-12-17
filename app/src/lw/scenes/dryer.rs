//! S5 dryer scene: single, split with the washer, and the 16 s dissolve between them (REF L2660-2720).
//! The dissolve renders both views into two preallocated buffers. Parity: `sc-dryer-*`.

use super::washer::{cdist, cloth_at, porthole_washer, timeline, WasherView};
use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{parse_rfc3339, LwData};
use crate::lw::gfx::canvas::{strip_fill, Canvas, H, W};
use crate::lw::gfx::color::{grad, hex, lerp, mix, p, scl, Rgb};
use crate::lw::gfx::font::{clock_small, measure, text, Align, ClockCfg, FontId, TextOpts};
use crate::lw::m;
use crate::lw::Wall;
use std::f64::consts::{PI, TAU};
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
        let dr = d.dryer(now)?;
        if dr.running != Some(true) {
            return None;
        }
        let el0 = dr
            .since
            .as_deref()
            .and_then(parse_rfc3339)
            .map_or(0.0, |s| f64::max(0.0, (wall.utc_s - s as f64) / 60.0));
        Some(DryerView {
            mode: if washer.is_some() {
                DryerMode::Split
            } else {
                DryerMode::Single
            },
            el0_min: m::floor(f64::min(el0, 999.0)),
            typical_min: f64::from(typical_min.max(1)),
            washer,
            clk: ClockCfg::default(),
        })
    }
}

pub struct DryerScene {
    pub view: DryerView,
    t: f64,
    /// Dissolve buffers, allocated on first use (W*H*3 each; Auto mode only).
    a: Vec<u8>,
    b: Vec<u8>,
}

impl DryerScene {
    pub fn new(view: DryerView) -> Self {
        DryerScene {
            view,
            t: 0.0,
            a: Vec::new(),
            b: Vec::new(),
        }
    }
}

const DUSK1: Rgb = p::DUSK1;
const WHITE: Rgb = hex("#ffffff");

fn opts_outline() -> TextOpts {
    TextOpts {
        outline: Some(hex("#000000")),
        ..TextOpts::default()
    }
}

fn dry_drum(cv: &mut Canvas, cx: f64, cy: f64, r: f64, t: f64) {
    let stops = [(0.0, hex("#ff7a3d")), (1.0, hex("#e0457b"))];
    let mut j = -r;
    while j <= r {
        let mut i = -r;
        while i <= r {
            if cdist(i, j) <= r + 0.3 {
                let f = (j + r) / (2.0 * r);
                let mut col = grad(&stops, f, Some(6));
                let sh = m::sin(
                    (i + m::round(m::sin(j * 0.8 + t * 5.0) * 1.5)) * 0.55 + j * 0.35 - t * 4.0,
                );
                if sh > 0.82 {
                    col = mix(col, hex("#ffc080"), 0.55);
                }
                cv.px(cx + i, cy + j, col, 1.0);
            }
            i += 1.0;
        }
        j += 1.0;
    }
    let (sx, sy) = (cx - 0.57 * (r - 3.0), cy - 0.82 * (r - 3.0));
    let (ex, ey) = (cx + 0.5 * (r - 3.0), cy + 0.87 * (r - 3.0));
    let tq = m::floor(t * 12.0) / 12.0;
    for i in 0..5 {
        let ph = (tq / 2.4 + i as f64 / 5.0) % 1.0;
        let (x, y);
        if ph < 0.62 {
            let a = lerp(100.0, 235.0, ph / 0.62) * PI / 180.0;
            x = cx + m::cos(a) * (r - 3.0);
            y = cy + m::sin(a) * (r - 3.0);
        } else {
            let u = (ph - 0.62) / 0.38;
            x = lerp(sx, ex, u);
            y = sy + (ey - sy) * u * u;
        }
        cloth_at(cv, i, x, y);
    }
    cv.arc(cx, cy, r - 2.0, PI * 1.05, PI * 1.45, WHITE, 0.35, 1.0);
}

fn porthole_dryer(cv: &mut Canvas, cx: f64, cy: f64, t: f64) {
    cv.ring(cx, cy, 11.0, hex("#e0457b"), 1.0, 2.0);
    dry_drum(cv, cx, cy, 9.0, t);
}

/// REF `typicalBar`: solid to elapsed, remaining hatched, tick at the head.
#[allow(clippy::too_many_arguments)]
fn typical_bar(
    cv: &mut Canvas,
    x0: i32,
    w: i32,
    y: i32,
    h: i32,
    el: f64,
    tot: f64,
    t: f64,
    label: bool,
) {
    let fw = i32::min(w, m::round(el / tot * w as f64) as i32);
    let rw = w - fw;
    let br = mix(
        DUSK1,
        WHITE,
        0.1 + 0.18 * (0.5 + 0.5 * m::sin(t * TAU / 2.4)),
    );
    let (fx0, fy) = (x0 as f64, y as f64);
    cv.rect(fx0, fy, fw, h, br, 1.0);
    if rw > 0 {
        let c = hex("#6a3a4a");
        let xr = (x0 + fw) as f64;
        cv.hl(xr, fy, rw, c, 1.0);
        cv.hl(xr, fy + (h - 1) as f64, rw, c, 1.0);
        cv.vl((x0 + w - 1) as f64, fy, h, c, 1.0);
        for x in (x0 + fw)..(x0 + w - 1) {
            for j in 1..(h - 1) {
                if (x + j) % 3 == 0 {
                    cv.px(x as f64, (y + j) as f64, hex("#8a4a55"), 1.0);
                }
            }
        }
        if label {
            let lw = measure(FontId::Mote, "TYPICAL", 1) as i32;
            let mut lx = if lw <= rw {
                x0 + fw + ((rw - lw) >> 1)
            } else {
                x0 + w - lw
            };
            if lx <= 63 && lx + lw >= 65 {
                // Never straddle the panel seam: move right of it, else to the bar end.
                lx = if 66 >= x0 + fw && 66 + lw <= x0 + w {
                    66
                } else {
                    x0 + w - lw
                };
            }
            text(
                cv,
                FontId::Mote,
                "TYPICAL",
                lx as f64,
                (y + h + 1) as f64,
                p::TEXT2,
                &TextOpts::default(),
            );
        }
    }
    let tick = i32::min(i32::max(fw - 1, 0), w - 1);
    cv.vl((x0 + tick) as f64, fy - 3.0, 3, p::TEXT, 1.0);
}

fn dryer_single(cv: &mut Canvas, t: f64, v: &DryerView) {
    let el = f64::min(v.el0_min + m::floor(t / 60.0), 999.0);
    let d = TextOpts::default();
    porthole_dryer(cv, 13.0, 13.0, t);
    text(cv, FontId::Glyph, "Dryer", 30.0, 3.0, p::TEXT, &d);
    let w0 = text(
        cv,
        FontId::Slab,
        &format!("{el}"),
        30.0,
        14.0,
        p::TEXT,
        &opts_outline(),
    ) as f64;
    let mx = 30.0 + w0 + 3.0;
    // "MIN" never straddles the panel seam.
    let mx = if mx <= 63.0 && mx + 11.0 >= 65.0 {
        66.0
    } else {
        mx
    };
    text(cv, FontId::Mote, "MIN", mx, 18.0, p::TEXT2, &d);
    text(cv, FontId::Mote, "RUNNING", 30.0, 33.0, DUSK1, &d);
    text(cv, FontId::Mote, "NO ETA", 66.0, 33.0, p::TEXT2, &d);
    typical_bar(cv, 3, 122, 44, 6, el, v.typical_min, t, true);
    text(
        cv,
        FontId::Mote,
        &format!("{el}M IN"),
        3.0,
        57.0,
        p::TEXT2,
        &d,
    );
    let avg = format!("AVG {}M", v.typical_min);
    let r = TextOpts {
        align: Align::Right,
        ..d
    };
    text(cv, FontId::Mote, &avg, 125.0, 57.0, p::TEXT2, &r);
}

fn dryer_split(cv: &mut Canvas, t: f64, v: &DryerView, w: &WasherView) {
    let d = TextOpts::default();
    let (el, rem) = (w.el(), w.rem);
    cv.vl(63.0, 4.0, 56, p::STRUCTURE, 0.6);
    porthole_washer(cv, 13.0, 13.0, t, w);
    let w0 = text(
        cv,
        FontId::Slab,
        &(m::round(rem) as i64).to_string(),
        30.0,
        6.0,
        p::TEXT,
        &opts_outline(),
    ) as f64;
    let ux = f64::min(30.0 + w0 + 3.0, 48.0);
    text(cv, FontId::Mote, "MIN", ux, 12.0, p::TEXT2, &d);
    text(cv, FontId::Mote, "LEFT", ux, 18.0, p::TEXT2, &d);
    timeline(
        cv,
        3,
        58,
        36,
        4,
        &w.steps,
        el,
        false,
        t,
        p::ACCENT,
        p::OK,
        false,
    );
    let name = fit(&w.name.to_uppercase(), 58);
    let fin = if w.known || w.done {
        format!("DONE {}", clock_small(w.fin_min, &v.clk))
    } else {
        "DONE ?".to_string()
    };
    text(cv, FontId::Mote, "WASH", 3.0, 45.0, p::ACCENT, &d);
    text(cv, FontId::Mote, &name, 3.0, 51.0, p::TEXT2, &d);
    text(cv, FontId::Mote, &fin, 3.0, 57.0, p::TEXT2, &d);
    let dl = f64::min(v.el0_min + m::floor(t / 60.0), 999.0);
    porthole_dryer(cv, 77.0, 13.0, t);
    let w1 = text(
        cv,
        FontId::Slab,
        &format!("{dl}"),
        94.0,
        6.0,
        p::TEXT,
        &opts_outline(),
    ) as f64;
    let ux = f64::min(94.0 + w1 + 3.0, 117.0);
    text(cv, FontId::Mote, "MIN", ux, 12.0, p::TEXT2, &d);
    text(cv, FontId::Mote, "IN", ux, 18.0, p::TEXT2, &d);
    typical_bar(cv, 67, 58, 36, 4, dl, v.typical_min, t, false);
    text(cv, FontId::Mote, "DRY", 67.0, 45.0, DUSK1, &d);
    let ty = format!("TYPICAL {}M", v.typical_min);
    text(cv, FontId::Mote, &ty, 67.0, 51.0, p::TEXT2, &d);
    text(cv, FontId::Mote, "NO ETA", 67.0, 57.0, p::TEXT2, &d);
}

/// Truncates `s` to at most `w` pixels of Mote.
fn fit(s: &str, w: usize) -> String {
    let mut o = s.to_string();
    while measure(FontId::Mote, &o, 1) > w && o.pop().is_some() {}
    o
}

fn draw_view(cv: &mut Canvas, t: f64, v: &DryerView, split: bool) {
    match (&v.washer, split) {
        (Some(w), true) => dryer_split(cv, t, v, w),
        _ => dryer_single(cv, t, v),
    }
}

/// REF `scenes.dryer.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &DryerView, a: &mut Vec<u8>, b: &mut Vec<u8>) {
    let ph = t % 16.0;
    match v.mode {
        DryerMode::Single => return draw_view(cv, t, v, false),
        DryerMode::Split => return draw_view(cv, t, v, true),
        DryerMode::Auto => {}
    }
    if ph < 7.5 || (8.0..15.5).contains(&ph) {
        return draw_view(cv, t, v, ph >= 8.0);
    }
    let first_split = ph >= 8.0;
    a.resize(W * H * 3, 0);
    b.resize(W * H * 3, 0);
    cv.render_to(a, |cv| {
        cv.clr();
        draw_view(cv, t, v, first_split);
    });
    cv.render_to(b, |cv| {
        cv.clr();
        draw_view(cv, t, v, !first_split);
    });
    let u = if ph < 8.0 { ph - 7.5 } else { ph - 15.5 } / 0.5;
    cv.dissolve(a, b, u);
}

/// REF `scenes.dryer.strip`.
pub fn strip(t: f64, v: &DryerView) -> Vec<Rgb> {
    let ph = t % 16.0;
    let split = ph >= 8.0;
    if split {
        return strip_fill(|_, u| {
            if u < 0.5 {
                scl(p::ACCENT, 0.6)
            } else {
                scl(DUSK1, 0.6)
            }
        });
    }
    let u0 = f64::min(1.0, (v.el0_min + t / 60.0) / v.typical_min);
    strip_fill(|_, u| {
        if u <= u0 {
            scl(DUSK1, 0.8)
        } else {
            scl(DUSK1, 0.1)
        }
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::{LwDryer, LwSnapshot};
    use crate::pages::LocalTime;

    fn wall(utc_s: f64) -> Wall {
        Wall {
            utc_s,
            local: LocalTime {
                year: 2026,
                month: 12,
                day: 17,
                weekday: 4,
                hour: 12,
                minute: 0,
                second: 0,
            },
        }
    }

    fn data(running: bool, since: Option<&str>, now: Instant) -> LwData {
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                dryer: Some(Some(LwDryer {
                    running: Some(running),
                    since: since.map(String::from),
                })),
                ..Default::default()
            },
            now,
            true,
        );
        d
    }

    #[test]
    fn elapsed_from_since() {
        let now = Instant::now();
        // 2026-12-17T12:00:00Z = 1_797_508_800; 37.5 minutes later.
        let w = wall(1_797_508_800.0 + 37.5 * 60.0);
        let d = data(true, Some("2026-12-17T12:00:00Z"), now);
        let v = DryerView::from_data(&d, now, &w, 45, None).unwrap();
        assert_eq!(
            (v.el0_min, v.typical_min, v.mode),
            (37.0, 45.0, DryerMode::Single)
        );
        let washer = Some(WasherView::from_ref("autosoak30", 5.0, true, false, 0.0));
        let v = DryerView::from_data(&d, now, &w, 45, washer).unwrap();
        assert_eq!(v.mode, DryerMode::Split);
        // Unknown or future `since` reads 0; a stopped dryer has no view.
        let v = DryerView::from_data(&data(true, None, now), now, &w, 60, None).unwrap();
        assert_eq!(v.el0_min, 0.0);
        let d = data(true, Some("2030-01-01T00:00:00Z"), now);
        assert_eq!(
            DryerView::from_data(&d, now, &w, 60, None).unwrap().el0_min,
            0.0
        );
        assert!(DryerView::from_data(&data(false, None, now), now, &w, 60, None).is_none());
    }
}
