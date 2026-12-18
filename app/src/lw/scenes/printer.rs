//! S6 printer (REF `scenes.printer`): a vase grows as the print progresses; the right half shows
//! the remaining time, layer, temperatures and progress. `prepare` shows the stage text instead of
//! the temperatures, `finish` and `failed` replace the time with DONE / FAILED. A job thumbnail,
//! when the slot holds this job's, replaces the vase (Rust only; the REF has none).
//! All text sits at x >= 70; long free text scrolls in a 54 px window (never truncated).
//! Parity: `printer-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{LwData, LwPrinter};
use crate::lw::gfx::canvas::{strip_color, strip_fill, Canvas};
use crate::lw::gfx::color::{clamp, grad, hex, mix, p, scl, Rgb};
use crate::lw::gfx::font::{marquee, text, FontId, TextOpts};
use crate::lw::gfx::text::clean;
use crate::lw::gfx::tween::tri;
use crate::lw::image::{Indexed, Slot};
use crate::lw::m;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 6;
/// Right column and its width.
const TX: f64 = 70.0;
const TW: f64 = 54.0;
const BLACK: Rgb = hex("#000000");
const STEEL: Rgb = hex("#8fa0c0");
const ROD: Rgb = hex("#2a3550");
/// Longest ETA shown (99:59).
const MAX_ETA_MIN: f64 = 5999.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrinterState {
    Prepare,
    Printing,
    Paused,
    Finish,
    Failed,
}

impl PrinterState {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "prepare" => Self::Prepare,
            "printing" => Self::Printing,
            "paused" => Self::Paused,
            "finish" => Self::Finish,
            "failed" => Self::Failed,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrinterView {
    pub state: PrinterState,
    /// 0..=100.
    pub progress: f64,
    /// Seconds remaining; `None` shows a dash.
    pub eta_s: Option<f64>,
    pub layer: Option<f64>,
    pub layers: Option<f64>,
    /// Celsius; shown in Fahrenheit when `fahrenheit`.
    pub nozzle_c: Option<f64>,
    pub bed_c: Option<f64>,
    pub stage: String,
    pub error: String,
    pub fahrenheit: bool,
    /// Gallery-treated job thumbnail (136x68), if the slot holds this job's.
    pub thumb: Option<Arc<Indexed>>,
}

impl PrinterView {
    /// The REF demo: printing, 62 %.
    pub fn demo() -> Self {
        PrinterView {
            state: PrinterState::Printing,
            progress: 62.0,
            eta_s: Some(5400.0),
            layer: Some(192.0),
            layers: Some(310.0),
            nozzle_c: Some(215.0),
            bed_c: Some(60.0),
            stage: String::new(),
            error: String::new(),
            fahrenheit: false,
            thumb: None,
        }
    }

    /// REF scenario `state` (`state`, `progress`, `eta`, `layer`, `layers`, `nozzle`, `bed`, `stage`,
    /// `error`, `unit`): parity and the simulator. Missing numbers read as unknown.
    pub fn from_state(v: &serde_json::Value) -> Option<Self> {
        Some(PrinterView {
            state: PrinterState::parse(v["state"].as_str()?)?,
            progress: v["progress"].as_f64().unwrap_or(0.0),
            eta_s: v["eta"].as_f64(),
            layer: v["layer"].as_f64(),
            layers: v["layers"].as_f64(),
            nozzle_c: v["nozzle"].as_f64(),
            bed_c: v["bed"].as_f64(),
            stage: v["stage"].as_str().unwrap_or("").into(),
            error: v["error"].as_str().unwrap_or("").into(),
            fahrenheit: v["unit"].as_str() == Some("f"),
            thumb: None,
        })
    }

    /// The `printer` block as a view; `None` when it is missing, expired or has no known job state.
    pub fn from_data(d: &LwData, now: Instant, fahrenheit: bool) -> Option<Self> {
        let pr = d.printer(now)?;
        Self::from_block(pr, d, fahrenheit)
    }

    fn from_block(pr: &LwPrinter, d: &LwData, fahrenheit: bool) -> Option<Self> {
        let state = PrinterState::parse(pr.state.as_deref()?)?;
        let thumb = pr.thumb_rev.and_then(|r| {
            d.images
                .0
                .get(Slot::Printer)
                .filter(|(rev, _)| *rev == r)
                .map(|(_, i)| i)
        });
        Some(PrinterView {
            state,
            progress: pr.progress_pct.unwrap_or(0.0).clamp(0.0, 100.0),
            eta_s: pr.eta_s,
            layer: pr.layer,
            layers: pr.layers,
            nozzle_c: pr.nozzle_c,
            bed_c: pr.bed_c,
            stage: pr.stage.as_deref().and_then(clean).unwrap_or_default(),
            error: pr.error.as_deref().and_then(clean).unwrap_or_default(),
            fahrenheit,
            thumb,
        })
    }
}

fn vase_hw(v: f64) -> f64 {
    let v = clamp(v, 0.0, 1.0);
    let mut h =
        5.0 + 13.5 * m::sin(PI * m::pow(clamp(v * 0.9 + 0.04, 0.0, 1.0), 0.75)) * (1.0 - 0.12 * v);
    if v < 0.06 {
        h += 1.5;
    }
    m::round(h)
}

/// `H:MM` of `sec`, capped at 99:59.
pub fn hm_text(sec: f64) -> String {
    let mn = m::floor(sec / 60.0).clamp(0.0, MAX_ETA_MIN) as i64;
    format!("{}:{:02}", mn / 60, mn % 60)
}

fn disp_temp(c: Option<f64>, f: bool) -> String {
    match c {
        None => "--".into(),
        Some(c) => format!(
            "{}",
            m::round(if f { c * 9.0 / 5.0 + 32.0 } else { c }) as i64
        ),
    }
}

fn num(v: Option<f64>) -> String {
    v.map_or_else(|| "--".into(), |x| format!("{}", m::round(x) as i64))
}

fn opts_outline() -> TextOpts {
    TextOpts {
        outline: Some(BLACK),
        ..TextOpts::default()
    }
}

/// The thumbnail: the centre 68x68 of the treated image, sampled down to 48x48 at (8, 8).
fn draw_thumb(cv: &mut Canvas, img: &Indexed) {
    let side = img.h.min(img.w);
    let x0 = (img.w - side) / 2;
    for j in 0..48usize {
        for i in 0..48usize {
            let sx = x0 + ((i as f64 + 0.5) * side as f64 / 48.0) as usize;
            let sy = ((j as f64 + 0.5) * side as f64 / 48.0) as usize;
            cv.px(
                (8 + i) as f64,
                (8 + j) as f64,
                img.at(sx.min(img.w - 1), sy.min(img.h - 1)),
                1.0,
            );
        }
    }
    cv.rect(7.0, 7.0, 50, 1, ROD, 1.0);
    cv.rect(7.0, 56.0, 50, 1, ROD, 1.0);
    cv.vl(7.0, 7.0, 50, ROD, 1.0);
    cv.vl(56.0, 7.0, 50, ROD, 1.0);
}

fn vase(cv: &mut Canvas, t: f64, run: bool, pr: f64) {
    let (cx, y0, y1) = (28.0, 14.0, 54.0);
    let mut x = 4.0;
    while x < 56.0 {
        cv.px(x, 54.0, hex("#14203a"), 1.0);
        x += 4.0;
    }
    let layer_y = y1 - m::round(pr * 40.0);
    let stops = [(0.0, hex("#e0457b")), (1.0, hex("#ff7a3d"))];
    let mut y = y0;
    while y <= y1 {
        let hw = vase_hw((y - y0) / 40.0);
        if y >= layer_y {
            let base = grad(&stops, (y - y0) / 40.0, Some(6));
            let mut x = cx - hw;
            while x <= cx + hw {
                let c = if (y as i64) % 2 == 0 {
                    scl(base, 0.84)
                } else {
                    base
                };
                cv.px(x, y, c, 1.0);
                x += 1.0;
            }
            cv.px(cx - hw, y, mix(base, hex("#ffffff"), 0.25), 1.0);
            if y == layer_y && run {
                let pu = 0.6 + 0.4 * (0.5 + 0.5 * m::sin(t * TAU));
                let mut x = cx - hw;
                while x <= cx + hw {
                    cv.px(x, y, mix(hex("#ff7a3d"), hex("#ffe0a0"), pu), 1.0);
                    x += 1.0;
                }
            }
        } else {
            cv.px(cx - hw, y, ROD, 1.0);
            cv.px(cx + hw, y, ROD, 1.0);
            if (y as i64) % 4 == 0 {
                cv.hl(cx - hw, y, (2.0 * hw + 1.0) as i32, ROD, 0.35);
            }
        }
        y += 1.0;
    }
    cv.rect(4.0, 55.0, 48, 2, ROD, 1.0);
    cv.hl(4.0, 55.0, 48, STEEL, 1.0);
    cv.rect(6.0, 57.0, 3, 3, ROD, 1.0);
    cv.rect(47.0, 57.0, 3, 3, ROD, 1.0);
    cv.vl(3.0, 11.0, 44, ROD, 1.0);
    cv.vl(53.0, 11.0, 44, ROD, 1.0);
    cv.hl(2.0, 10.0, 52, STEEL, 1.0);
    cv.hl(2.0, 11.0, 52, ROD, 1.0);
    let hw_l = vase_hw((layer_y - y0) / 40.0);
    let tq = if run {
        m::floor(t * 12.0) / 12.0
    } else {
        0.25 / 0.55
    };
    let nx = m::round(cx + hw_l * (tri(tq * 0.55) * 2.0 - 1.0));
    let mut y = 13.0;
    while y < layer_y - 4.0 {
        cv.px(nx, y, STEEL, 0.8);
        y += 2.0;
    }
    cv.rect(nx - 3.0, 9.0, 7, 4, STEEL, 1.0);
    cv.hl(nx - 3.0, 12.0, 7, hex("#6b7ca0"), 1.0);
    cv.sprite(
        &["#####", ".###.", "..#.."],
        &[('#', hex("#bfc9e0"))],
        nx - 2.0,
        layer_y - 4.0,
        false,
        1.0,
    );
    cv.disc(
        nx,
        layer_y - 1.0,
        2.0,
        hex("#ff7a3d"),
        if run { 0.35 } else { 0.15 },
    );
    cv.px(nx, layer_y - 1.0, hex("#ffe0a0"), 1.0);
    cv.px(nx, layer_y, hex("#fff1dc"), 1.0);
    if run && (m::floor(t * 10.0) as i64) % 2 != 0 {
        cv.px(
            nx + ((m::floor(t * 7.0) as i64) % 3) as f64 - 1.0,
            layer_y + 1.0,
            hex("#ffd23f"),
            1.0,
        );
    }
}

pub fn render(cv: &mut Canvas, t: f64, v: &PrinterView) {
    use PrinterState as S;
    let (run, fin, bad) = (
        v.state == S::Printing,
        v.state == S::Finish,
        v.state == S::Failed,
    );
    let (hold, prep) = (v.state == S::Paused, v.state == S::Prepare);
    let pr = v.progress / 100.0;
    match &v.thumb {
        Some(img) => draw_thumb(cv, img),
        None => vase(cv, t, run, pr),
    }
    let o = TextOpts::default();
    let (lab, lc) = if fin || bad {
        ("PRINT", p::TEXT2)
    } else if hold {
        ("PAUSED", p::WARN)
    } else if prep {
        ("PREPARING", p::ACCENT)
    } else {
        ("ETA", p::TEXT2)
    };
    text(cv, FontId::Mote, lab, TX, 4.0, lc, &o);
    if fin {
        text(cv, FontId::Slab, "DONE", TX, 11.0, p::OK, &opts_outline());
    } else if bad {
        text(cv, FontId::Glyph, "FAILED", TX, 14.0, p::DANGER, &o);
    } else {
        let eta = v.eta_s.map_or_else(|| "-:--".into(), hm_text);
        text(cv, FontId::Slab, &eta, TX, 11.0, p::TEXT, &opts_outline());
    }
    let layers = v
        .layers
        .map_or(String::new(), |l| format!("/{}", m::round(l) as i64));
    let line = format!("L{}{layers}", num(v.layer));
    text(cv, FontId::Mote, &line, TX, 30.0, p::TEXT, &o);
    if prep && !v.stage.is_empty() {
        marquee(cv, FontId::Mote, &v.stage, TX, 38.0, TW, p::DUSK1, t, &o);
    } else if bad && !v.error.is_empty() {
        marquee(cv, FontId::Mote, &v.error, TX, 38.0, TW, p::DANGER, t, &o);
    } else {
        let nb = format!(
            "N{} B{}",
            disp_temp(v.nozzle_c, v.fahrenheit),
            disp_temp(v.bed_c, v.fahrenheit)
        );
        text(cv, FontId::Mote, &nb, TX, 38.0, p::DUSK1, &o);
    }
    let pc = if fin {
        p::OK
    } else if bad {
        p::DANGER
    } else if hold {
        p::WARN
    } else {
        p::ACCENT
    };
    let pct = format!("{}%", m::round(v.progress) as i64);
    text(cv, FontId::Glyph, &pct, TX, 46.0, pc, &o);
    cv.hl(TX, 58.0, 54, p::STRUCTURE, 1.0);
    cv.hl(TX, 58.0, m::round(54.0 * pr) as i32, pc, 1.0);
}

pub fn strip(v: &PrinterView) -> Vec<Rgb> {
    let pr = clamp(v.progress / 100.0, 0.0, 1.0);
    match v.state {
        PrinterState::Finish => strip_color(p::OK, 0.4),
        PrinterState::Failed => strip_color(p::DANGER, 0.5),
        s => {
            let col = match s {
                PrinterState::Paused => p::WARN,
                PrinterState::Prepare => p::ACCENT,
                _ => p::DUSK1,
            };
            strip_fill(move |_, u| if u <= pr { col } else { scl(col, 0.1) })
        }
    }
}

pub struct PrinterScene {
    pub view: PrinterView,
}

impl PrinterScene {
    pub fn new(view: PrinterView) -> Self {
        PrinterScene { view }
    }
}

impl Scene for PrinterScene {
    fn id(&self) -> &'static str {
        "printer"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(&self.view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::LwSnapshot;
    use crate::lw::gfx::font::measure;

    fn data(p: LwPrinter, now: Instant) -> LwData {
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                printer: Some(Some(p)),
                ..Default::default()
            },
            now,
            true,
        );
        d
    }

    #[test]
    fn view_from_block() {
        let now = Instant::now();
        let p = LwPrinter {
            state: Some("printing".into()),
            progress_pct: Some(250.0),
            eta_s: Some(600.0),
            nozzle_c: Some(215.0),
            stage: Some("Heatbed preheating".into()),
            ..Default::default()
        };
        let d = data(p.clone(), now);
        let v = PrinterView::from_data(&d, now, true).unwrap();
        assert_eq!(
            (v.state, v.progress, v.fahrenheit, v.stage.as_str()),
            (PrinterState::Printing, 100.0, true, "Heatbed preheating")
        );
        // Unknown or missing state: no card.
        for st in [None, Some("idle"), Some("slicing")] {
            let d = data(
                LwPrinter {
                    state: st.map(String::from),
                    ..p.clone()
                },
                now,
            );
            assert!(PrinterView::from_data(&d, now, false).is_none(), "{st:?}");
        }
        assert!(PrinterView::from_data(&LwData::default(), now, false).is_none());
    }

    #[test]
    fn thumbnail_only_while_the_slot_holds_this_jobs() {
        use crate::lw::image::{process, Treat};
        let now = Instant::now();
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            64,
            64,
            image::Rgb([200, 80, 20]),
        ))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
        let img = Arc::new(process(&png, Treat::Gallery).unwrap());
        let d = data(
            LwPrinter {
                state: Some("printing".into()),
                thumb_rev: Some(7),
                ..Default::default()
            },
            now,
        );
        assert!(PrinterView::from_data(&d, now, false)
            .unwrap()
            .thumb
            .is_none());
        d.images.0.install(Slot::Printer, 7, img.clone());
        assert!(PrinterView::from_data(&d, now, false)
            .unwrap()
            .thumb
            .is_some());
        d.images.0.install(Slot::Printer, 8, img);
        assert!(PrinterView::from_data(&d, now, false)
            .unwrap()
            .thumb
            .is_none());
    }

    #[test]
    fn worst_case_text_fits_the_right_half() {
        // Right column x 70..=127: 58 px.
        for (font, s) in [
            (FontId::Slab, hm_text(1e9)),
            (FontId::Slab, "DONE".into()),
            (FontId::Glyph, "FAILED".into()),
            (FontId::Mote, "L99999/99999".into()),
            (
                FontId::Mote,
                format!(
                    "N{} B{}",
                    disp_temp(Some(999.0), true),
                    disp_temp(Some(999.0), true)
                ),
            ),
            (FontId::Mote, "PREPARING".into()),
            (FontId::Glyph, "100%".into()),
        ] {
            let w = measure(font, &s, 1);
            assert!(70 + w <= 128, "{s}: {w}");
        }
        assert_eq!(hm_text(1e9), "99:59");
        assert_eq!(hm_text(5400.0), "1:30");
        assert_eq!(disp_temp(Some(215.0), true), "419");
        assert_eq!(disp_temp(None, false), "--");
    }
}
