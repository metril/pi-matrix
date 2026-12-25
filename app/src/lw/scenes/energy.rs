//! S8 energy scene (REF L2805-2895): stacked circuit bar, bus animation, sparkline, UPS row,
//! outage mode. Parity: `sc-energy-*`.
//! Runtime: up to 5 circuits in snapshot order, labels with a seam-safe fallback; up to 5 UPS.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::energy_hist::EnergyHist;
use crate::lw::gfx::canvas::{strip_fill, Canvas, STRIPN};
use crate::lw::gfx::color::{clamp, hex, lerp, p, scl, Rgb};
use crate::lw::gfx::font::{measure, text, Align, FontId, TextOpts};
use crate::lw::m;
use crate::lw::world::common::Mb;
use std::f64::consts::{LN_10, TAU};
use std::time::Instant;

const BLACK: Rgb = hex("#000000");
const BUS: Rgb = hex("#3a4a70");
const BUS_OUT: Rgb = hex("#1a2238");
/// REF `ESEG` colours by circuit index.
const ESEG_COL: [Rgb; 7] = [
    hex("#3b82f6"),
    hex("#7a6cf0"),
    hex("#ff7a3d"),
    hex("#2fb8c0"),
    hex("#ffd23f"),
    hex("#ff5fa2"),
    hex("#6fd04a"),
];
/// Runtime circuit palette, by circuit identity (position in the configured list), not watts rank.
/// OKLCh source (hue, L, C): 25/.76/.143, 76.4/.73/.153, 127.9/.77/.17, 179.3/.74/.135,
/// 230.7/.72/.144, 282.1/.78/.114, 333.6/.75/.17; hues 360/7 apart, C reduced until in sRGB.
const RT_COL: [Rgb; 7] = [
    hex("#ff8a82"),
    hex("#dd9800"),
    hex("#95c842"),
    hex("#00c6ad"),
    hex("#05b3ed"),
    hex("#acaeff"),
    hex("#ec81db"),
];
/// Segment/swatch colour: REF demo by bar index, runtime by circuit identity.
fn circ_col(v: &EnergyView, i: usize) -> Rgb {
    let c = v.circuits[i].ci % MAX_CIRC;
    if v.legend {
        RT_COL[c]
    } else {
        ESEG_COL[c]
    }
}
/// Runtime: circuits shown on the bar.
const MAX_CIRC: usize = 7;
/// Legend rows (Mote text top y) under the runtime bar.
const LEG_Y: [f64; 2] = [28.0, 35.0];
/// Legend swatch width plus gap to its label, and the minimum gap between entries.
const SW_W: f64 = 3.0;
const SW_GAP: f64 = 2.0;
const ENT_GAP: f64 = 3.0;
const ESEG_LAB: [&[&str]; 5] = [
    &["S1", "S"],
    &["S2", "S"],
    &["DSK", "D"],
    &["LAB", "L"],
    &["APP", "AP", "A"],
];
/// REF `EUPS`: name, load.
const EUPS: [(&str, f64); 5] = [
    ("SH", 0.0),
    ("S1", 33.0),
    ("S2", 30.0),
    ("W1", 12.0),
    ("W2", 9.0),
];
const UPS_X: [f64; 5] = [4.0, 24.0, 44.0, 74.0, 94.0];

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct EnergyCircuit {
    /// Label candidates, longest first (REF `lab`); a `"<first> <w>"` form is tried before them.
    pub labels: Vec<String>,
    pub w: f64,
    /// Colour identity: position in the configured circuit list (stable across watts rank).
    pub ci: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnergyUps {
    /// Up to 5 characters.
    pub name: String,
    /// Load %, drives the small bar (REF `EUPS[i][1]`).
    /// `None` (no sensor): no load tick.
    pub load_pct: Option<f64>,
    /// Charge 0..1 (REF 1.0 unless on battery); `None`: empty battery shell, no fill.
    pub charge: Option<f64>,
    pub on_battery: bool,
    /// REF demo: on-battery charge drains 0.3 per 30 s from `charge` (runtime shows `charge` as is).
    pub demo_drain: bool,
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
    /// Runtime layout: legend under the bar instead of inline labels (REF demo: false).
    pub legend: bool,
}

/// REF `CHART`: `rng(3)` demo day curve.
fn ref_chart() -> Vec<f64> {
    let mut r = Mb(3);
    let mut out: Vec<f64> = (0..48)
        .map(|h| {
            let hr = h as f64 / 2.0;
            let g = |c: f64, w: f64| m::exp(-m::pow((hr - c) / w, 2.0));
            260.0
                + 380.0 * g(7.5, 1.3)
                + 820.0 * g(19.0, 2.0)
                + 150.0 * g(13.0, 2.0)
                + r.frac() * 90.0
        })
        .collect();
    out[47] = 640.0;
    out
}

impl EnergyView {
    /// REF demo: `mode` is `normal`, `peak` or `outage`.
    pub fn from_ref(mode: &str) -> Self {
        let dk = if mode == "peak" { 900.0 } else { 220.0 };
        let ws = [542.0, 303.0, dk, 273.0, 109.0];
        let circuits: Vec<EnergyCircuit> = ws
            .iter()
            .zip(ESEG_LAB)
            .enumerate()
            .map(|(ci, (&w, l))| EnergyCircuit {
                labels: l.iter().map(|s| s.to_string()).collect(),
                w,
                ci,
            })
            .collect();
        let total_w: f64 = ws.iter().sum();
        let outage = mode == "outage";
        let mut chart: Vec<f64> = ref_chart().iter().map(|v| v + 750.0).collect();
        chart[47] = total_w;
        EnergyView {
            total_w,
            circuits,
            ups: EUPS
                .iter()
                .enumerate()
                .map(|(i, &(n, l))| {
                    let onb = outage && i < 3;
                    EnergyUps {
                        name: n.into(),
                        load_pct: Some(l),
                        charge: Some(if onb { 0.7 } else { 1.0 }),
                        on_battery: onb,
                        demo_drain: onb,
                    }
                })
                .collect(),
            chart,
            outage,
            outage_line: "SH 24M  SRV 9M".into(),
            legend: false,
        }
    }

    /// Runtime view; `hist.series(house_w)` feeds the sparkline. `None` without a fresh energy block.
    pub fn from_data(d: &LwData, now: Instant, hist: &EnergyHist) -> Option<Self> {
        let e = d.energy(now)?;
        let circuits: Vec<EnergyCircuit> = e
            .circuits
            .iter()
            .take(MAX_CIRC)
            .enumerate()
            .map(|(ci, c)| EnergyCircuit {
                labels: label_options(&clean(&c.label)),
                w: c.w.unwrap_or(0.0).max(0.0),
                ci,
            })
            .collect();
        let mut circuits = circuits;
        circuits.sort_by(|a, b| b.w.total_cmp(&a.w));
        let sum: f64 = circuits.iter().map(|c| c.w).sum();
        let total_w = e.house_w.unwrap_or(sum).max(0.0);
        let ups: Vec<EnergyUps> = e
            .ups
            .iter()
            .take(5)
            .map(|u| EnergyUps {
                name: clean(&u.name)
                    .chars()
                    .take(5)
                    .collect::<String>()
                    .to_uppercase(),
                load_pct: u.load_pct,
                charge: u.charge_pct.map(|c| clamp(c / 100.0, 0.0, 1.0)),
                on_battery: u.on_battery == Some(true),
                demo_drain: false,
            })
            .collect();
        let outage = e.on_battery_any == Some(true) || ups.iter().any(|u| u.on_battery);
        let mut outage_line = String::new();
        for u in e.ups.iter().filter(|u| u.on_battery == Some(true)) {
            if let Some(r) = u.runtime_min {
                if !outage_line.is_empty() {
                    outage_line.push_str("  ");
                }
                let n: String = clean(&u.name).chars().take(3).collect();
                outage_line.push_str(&format!("{} {}M", n.to_uppercase(), r.round() as i64));
            }
        }
        Some(EnergyView {
            total_w,
            circuits,
            ups,
            chart: hist.series(total_w),
            outage,
            outage_line,
            legend: true,
        })
    }
}

/// Runtime label: the whole text (max 5 chars), never shortened; omitted if no slot fits.
fn clean(s: &str) -> String {
    crate::lw::gfx::text::display_text(s).unwrap_or_default()
}

fn label_options(label: &str) -> Vec<String> {
    let s: String = label.to_uppercase().chars().take(5).collect();
    if s.is_empty() {
        vec![]
    } else {
        vec![s]
    }
}

pub struct EnergyScene {
    pub view: EnergyView,
    t: f64,
    /// Label placement for the circuits it was computed from; reused while they are unchanged.
    slots: Option<(Vec<EnergyCircuit>, Vec<EnergyUps>, Layout)>,
}

impl EnergyScene {
    pub fn new(view: EnergyView) -> Self {
        EnergyScene {
            view,
            t: 0.0,
            slots: None,
        }
    }
}

fn big_text(tot: f64) -> (String, bool) {
    if tot >= 10000.0 {
        // 10+ kW: one decimal, capped, so the unit stays clear of the seam.
        (format!("{:.1}", (tot / 1000.0).min(99.9)), true)
    } else if tot >= 1000.0 {
        (format!("{:.2}", tot / 1000.0), true)
    } else {
        (format!("{}", m::round(tot) as i64), false)
    }
}

fn mote(cv: &mut Canvas, s: &str, x: f64, y: f64, c: Rgb, align: Align) {
    text(
        cv,
        FontId::Mote,
        s,
        x,
        y,
        c,
        &TextOpts {
            align,
            ..TextOpts::default()
        },
    );
}

/// Label under each segment: (text, x). Never straddles the panel seam; the full label is
/// moved (in its segment, else nearest free slot) before any shorter form is used; the
/// `"<label> <watts>"` form is only an upgrade where it fits its own segment.
fn place_labels(circuits: &[EnergyCircuit], edges: &[(f64, f64)]) -> Vec<Option<(String, f64)>> {
    let n = edges.len();
    let seg = |i: usize| {
        let (x0, e1) = edges[i];
        (x0, e1 - if i < n - 1 { 1.0 } else { 0.0 })
    };
    let straddles = |c: f64, lw: f64| c <= 63.0 && c + lw >= 65.0;
    let free = |c: f64, lw: f64, used: &[(f64, f64)]| {
        !used
            .iter()
            .any(|&(u0, u1)| c < u1 + 2.0 && c + lw > u0 - 2.0)
    };
    let inside = |x0: f64, x1: f64, lw: f64| {
        let mut v = vec![
            x0 + (((x1 - x0) - lw) as i64 >> 1) as f64,
            63.0 - lw,
            65.0,
            x0,
            x1 - lw,
        ];
        v.retain(|&c| c >= x0 && c + lw <= x1);
        v
    };
    let mut out: Vec<Option<(String, f64)>> = vec![None; n];
    let mut used: Vec<(f64, f64)> = Vec::new();
    for i in 0..n {
        let (x0, x1) = seg(i);
        let c = &circuits[i];
        'lab: for (k, o) in c.labels.iter().enumerate() {
            let lw = measure(FontId::Mote, o, 1) as f64;
            let mut cands = inside(x0, x1, lw);
            let mut overflow = k == 0 && x1 - x0 >= 8.0;
            loop {
                for &cx0 in &cands {
                    if !straddles(cx0, lw) && free(cx0, lw, &used) {
                        used.push((cx0, cx0 + lw));
                        out[i] = Some((o.clone(), cx0));
                        break 'lab;
                    }
                }
                if !overflow {
                    break;
                }
                overflow = false;
                let mid = (x0 + x1) / 2.0 - lw / 2.0;
                cands = (1..=(127.0 - lw) as i64).map(|c| c as f64).collect();
                cands.sort_by(|a, b| (a - mid).abs().total_cmp(&(b - mid).abs()));
            }
        }
    }
    // Upgrade to "<label> <watts>" where it fits inside its own segment.
    for i in 0..n {
        let (x0, x1) = seg(i);
        let c = &circuits[i];
        let (Some(f), Some((cur, cx))) = (c.labels.first(), out[i].clone()) else {
            continue;
        };
        if &cur != f {
            continue;
        }
        let o = format!("{} {}", f, m::round(c.w) as i64);
        let lw = measure(FontId::Mote, &o, 1) as f64;
        let me = measure(FontId::Mote, &cur, 1) as f64;
        let others: Vec<(f64, f64)> = used
            .iter()
            .copied()
            .filter(|&u| u != (cx, cx + me))
            .collect();
        if let Some(nx) = inside(x0, x1, lw)
            .into_iter()
            .find(|&nx| !straddles(nx, lw) && free(nx, lw, &others))
        {
            for u in used.iter_mut().filter(|u| **u == (cx, cx + me)) {
                *u = (nx, nx + lw);
            }
            out[i] = Some((o, nx));
        }
    }
    out
}

/// REF `scenes.energy.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &EnergyView) {
    render_with(cv, t, v, &layout(v));
}

#[derive(Clone, Debug, PartialEq)]
struct LegendItem {
    idx: usize,
    x: f64,
    row: usize,
}

struct Layout {
    slots: Slots,
    legend: Vec<LegendItem>,
    /// UPS (index, battery x) to draw.
    ups: Vec<(usize, f64)>,
    /// Room for the OK/BAT tag at the right edge.
    tag: bool,
}

fn ncirc(v: &EnergyView) -> usize {
    v.circuits.len().min(if v.legend { MAX_CIRC } else { 5 })
}

fn layout(v: &EnergyView) -> Layout {
    if v.legend {
        let (ups, tag) = ups_layout(&v.ups);
        Layout {
            slots: vec![],
            legend: legend_layout(&v.circuits),
            ups,
            tag,
        }
    } else {
        Layout {
            slots: place_labels(&v.circuits, &seg_edges(v, ncirc(v))),
            legend: vec![],
            ups: (0..v.ups.len().min(5)).map(|i| (i, UPS_X[i])).collect(),
            tag: true,
        }
    }
}

/// Runtime UPS row: each cell is its whole name (>= battery icon width), cells >= 3 px apart,
/// filled left-to-right per half-panel, none across the seam. If not all fit, the lowest-priority
/// UPS (on battery first, then list order) are dropped.
fn ups_layout(ups: &[EnergyUps]) -> (Vec<(usize, f64)>, bool) {
    let cell = |u: &EnergyUps| (measure(FontId::Mote, &u.name, 1) as f64).max(14.0);
    let place = |keep: &[bool]| -> Option<(Vec<(usize, f64)>, f64)> {
        let (mut half, mut cur, mut out) = (0, 2.0, vec![]);
        for (i, u) in ups.iter().enumerate().filter(|&(i, _)| keep[i]) {
            let w = cell(u);
            if half == 0 && cur + w > 63.0 {
                half = 1;
                cur = 65.0;
            }
            if cur + w > 127.0 {
                return None;
            }
            out.push((i, cur + ((w - 10.0) / 2.0).floor()));
            cur += w + ENT_GAP;
        }
        Some((out, if half == 1 { cur } else { 0.0 }))
    };
    let mut order: Vec<usize> = (0..ups.len().min(5)).collect();
    order.sort_by_key(|&i| !ups[i].on_battery);
    let mut keep = vec![false; ups.len()];
    let mut best = (vec![], 0.0);
    for i in order {
        keep[i] = true;
        match place(&keep) {
            Some(r) => best = r,
            None => keep[i] = false,
        }
    }
    (best.0, best.1 <= 110.0)
}

/// Legend entries by watts descending, filled left-to-right per half-panel row (never across
/// the seam), >= `ENT_GAP` apart; entries that do not fit in the 2 rows are dropped whole.
fn legend_layout(circuits: &[EnergyCircuit]) -> Vec<LegendItem> {
    let mut order: Vec<usize> = (0..circuits.len().min(MAX_CIRC))
        .filter(|&i| circuits[i].labels.first().is_some_and(|l| !l.is_empty()))
        .collect();
    order.sort_by(|&a, &b| circuits[b].w.total_cmp(&circuits[a].w));
    let mut out = Vec::new();
    let (mut row, mut half, mut cur) = (0usize, 0usize, 2.0);
    for i in order {
        let lw = measure(FontId::Mote, &circuits[i].labels[0], 1) as f64;
        let ew = SW_W + SW_GAP + lw;
        loop {
            let lim = if half == 0 { 63.0 } else { 127.0 };
            if cur + ew <= lim {
                break;
            }
            half += 1;
            if half > 1 {
                half = 0;
                row += 1;
            }
            cur = if half == 0 { 2.0 } else { 66.0 };
            if row >= LEG_Y.len() {
                return out;
            }
        }
        out.push(LegendItem {
            idx: i,
            x: cur,
            row,
        });
        cur += ew + ENT_GAP;
    }
    out
}

fn seg_edges(v: &EnergyView, n: usize) -> Vec<(f64, f64)> {
    let (bxa, bw) = (2.0, 124.0);
    let nrg: f64 = v.circuits.iter().take(n).map(|c| c.w).sum();
    let mut edges: Vec<(f64, f64)> = Vec::with_capacity(n);
    if nrg > 0.0 {
        let mut acc = 0.0;
        for c in v.circuits.iter().take(n) {
            let w0 = m::round(bw * acc / nrg);
            acc += c.w;
            edges.push((bxa + w0, bxa + m::round(bw * acc / nrg)));
        }
    }
    edges
}

type Slots = Vec<Option<(String, f64)>>;

fn render_with(cv: &mut Canvas, t: f64, v: &EnergyView, lay: &Layout) {
    let (tot, out) = (v.total_w, v.outage);
    let col = if tot < 1600.0 {
        p::OK
    } else if tot < 2500.0 {
        p::WARN
    } else {
        p::DANGER
    };
    let dim = if out { 0.4 } else { 1.0 };
    let (big, kw) = big_text(tot);
    let tw = text(
        cv,
        FontId::Slab,
        &big,
        2.0,
        2.0,
        col,
        &TextOpts {
            outline: Some(BLACK),
            ..TextOpts::default()
        },
    );
    text(
        cv,
        FontId::Glyph,
        if kw { "KW" } else { "W" },
        (2 + tw + 3) as f64,
        9.0,
        p::TEXT2,
        &TextOpts::default(),
    );
    // Pole icon and bus.
    let pc = if out { hex("#3a4660") } else { p::TEXT2 };
    cv.vl(69.0, 4.0, 11, pc, 1.0);
    cv.hl(66.0, 5.0, 7, pc, 1.0);
    cv.hl(67.0, 8.0, 5, pc, 1.0);
    cv.px(66.0, 6.0, pc, 1.0);
    cv.px(72.0, 6.0, pc, 1.0);
    let (bx0, bx1, by) = (74.0, 125.0, 15.0);
    let busc = if out { BUS_OUT } else { BUS };
    cv.hl(bx0, by, (bx1 - bx0 + 1.0) as i32, busc, 1.0);
    cv.hl(70.0, by, 4, busc, 1.0);
    // Stacked bar: segments are normalised to the circuit sum.
    let (bya, bh) = if v.legend { (19.0, 7) } else { (24.0, 11) };
    let n = ncirc(v);
    let edges = seg_edges(v, n);
    for (i, &(e0, e1)) in edges.iter().enumerate() {
        let x0 = e0;
        let x1 = e1 - if i < n - 1 { 1.0 } else { 0.0 };
        let cc = circ_col(v, i);
        cv.rect(x0, bya, (x1 - x0) as i32, bh, scl(cc, 0.9 * dim), 1.0);
        cv.hl(x0, bya, (x1 - x0) as i32, scl(cc, dim), 1.0);
        cv.hl(
            x0,
            bya + (bh - 1) as f64,
            (x1 - x0) as i32,
            scl(cc, 0.55 * dim),
            1.0,
        );
        if let Some(Some((o, cx0))) = lay.slots.get(i) {
            mote(
                cv,
                o,
                *cx0,
                bya + bh as f64 + 2.0,
                scl(cc, 0.95),
                Align::Left,
            );
        }
        if i < n - 1 {
            cv.vl(x1, bya, bh, BLACK, 1.0);
        }
        let dx = drop_x(x0, x1);
        if !out && dx >= bx0 {
            cv.vl(dx, by + 1.0, (bya - by - 1.0) as i32, BUS, 1.0);
        }
    }
    for it in &lay.legend {
        let cc = circ_col(v, it.idx);
        let y = LEG_Y[it.row];
        cv.rect(it.x, y + 1.0, SW_W as i32, 3, scl(cc, 0.95 * dim), 1.0);
        mote(
            cv,
            &v.circuits[it.idx].labels[0],
            it.x + SW_W + SW_GAP,
            y,
            if out { p::TEXT2 } else { p::TEXT },
            Align::Left,
        );
    }
    let lg = m::ln(tot.max(50.0) / 50.0) / LN_10;
    if !out {
        let cn = m::round(3.0 + 4.0 * lg) as i32;
        let sp = 14.0 + 14.0 * lg;
        let l = bx1 - bx0;
        for i in 0..cn {
            let ps = (t * sp + i as f64 * l / cn as f64) % l;
            cv.px(bx0 + ps, by, col, 1.0);
            cv.px(bx0 + ps - 1.0, by, col, 0.45);
        }
        for (i, &(e0, e1)) in edges.iter().enumerate() {
            let dxx = drop_x(e0, e1);
            if dxx < bx0 {
                continue;
            }
            let q = (t * (8.0 + 8.0 * lg) + i as f64 * 3.3) % 8.0;
            cv.px(dxx, by + 1.0 + q, col, 1.0);
            cv.px(dxx, by + q, col, 0.45);
        }
    } else {
        mote(cv, "ON BATTERY", 84.0, 3.0, p::WARN, Align::Left);
        let mut line = v.outage_line.clone();
        while !line.is_empty() && measure(FontId::Mote, &line, 1) > 52 {
            line.pop();
        }
        mote(cv, &line, 74.0, 9.0, p::WARN, Align::Left);
    }
    // The runtime layout leaves two rows free above the sparkline: it and the UPS names move up,
    // clear of the batteries.
    let up = if v.legend { 2.0 } else { 0.0 };
    // 24 h sparkline.
    let ch = |i: usize| v.chart.get(i).copied().unwrap_or(0.0);
    for x in 0..128 {
        let f = x as f64 / 127.0 * 46.0;
        let i0 = m::floor(f) as usize;
        let val = lerp(ch(i0), ch((i0 + 1).min(47)), f - i0 as f64);
        let hh = m::round(clamp(val / 2600.0, 0.0, 1.0) * 7.0) as i32 + 1;
        for j in 0..hh {
            let c = if j == hh - 1 {
                hex("#6a8ad0")
            } else {
                hex("#1c2a78")
            };
            cv.px(x as f64, (50 - j) as f64 - up, c, 1.0);
        }
    }
    cv.vl(
        127.0,
        43.0 - up,
        8,
        p::TEXT,
        0.45 + 0.4 * (0.5 + 0.5 * m::sin(t * TAU / 3.0)),
    );
    // UPS row.
    let blink = t % 1.0 < 0.5;
    for &(i, bx) in &lay.ups {
        let u = &v.ups[i];
        let onb = u.on_battery;
        let lvl = u.charge.map(|c| {
            if onb && u.demo_drain {
                c - ((t % 30.0) / 30.0) * 0.3
            } else {
                c
            }
        });
        let bc = if onb {
            if blink {
                p::WARN
            } else {
                hex("#6a4a10")
            }
        } else {
            p::OK
        };
        let shell = if onb { bc } else { p::TEXT2 };
        mote(
            cv,
            &u.name,
            bx + 5.0,
            52.0 - up,
            if onb { p::WARN } else { p::TEXT2 },
            Align::Center,
        );
        cv.rect(bx, 57.0, 10, 6, shell, 1.0);
        cv.rect(bx + 1.0, 58.0, 8, 4, hex("#14203a"), 1.0);
        cv.rect(bx + 10.0, 59.0, 1, 2, shell, 1.0);
        if let Some(lvl) = lvl {
            cv.rect(
                bx + 1.0,
                58.0,
                (m::round(8.0 * lvl) as i32).max(1),
                4,
                bc,
                1.0,
            );
        }
        if let Some(lp) = u.load_pct {
            let r = (m::round(5.0 * lp / 50.0) as i32).clamp(0, 5);
            cv.vl(
                bx + 12.0,
                (62 - r) as f64,
                r.max(1),
                if onb { p::WARN } else { p::TEXT2 },
                1.0,
            );
        }
    }
    if lay.tag {
        mote(
            cv,
            if out { "BAT" } else { "OK" },
            113.0,
            57.0,
            if out { p::WARN } else { p::OK },
            Align::Left,
        );
    }
}

/// Conduit column of a segment: never on the seam (63..64).
fn drop_x(e0: f64, e1: f64) -> f64 {
    let dx = m::round((e0 + e1) / 2.0);
    if (63.0..=64.0).contains(&dx) {
        65.0
    } else {
        dx
    }
}

/// REF `scenes.energy.strip` (comets; outage: blink).
pub fn strip(t: f64, v: &EnergyView) -> Vec<Rgb> {
    let tot = v.total_w;
    let col = if v.outage {
        p::WARN
    } else if tot < 1600.0 {
        p::OK
    } else if tot < 2500.0 {
        p::WARN
    } else {
        p::DANGER
    };
    // Capped so each LED sees at most 3 comets/s (3 heads, one lap per second): no strobing.
    let sp = ((14.0 + tot / 100.0) * 0.9).min(2.0 * STRIPN as f64);
    let mut o = strip_fill(|_, _| [0, 0, 0]);
    if v.outage {
        let b = 0.3 + 0.5 * if t % 1.0 < 0.5 { 1.0 } else { 0.0 };
        for c in o.iter_mut() {
            *c = scl(col, b * 0.4);
        }
        return o;
    }
    let sn = STRIPN as f64;
    for k in 0..3 {
        let head = ((t * sp / 2.0 + k as f64 * sn / 3.0) % sn + sn) % sn;
        for d in 0..7 {
            let idx = (m::round(head - d as f64) as i64).rem_euclid(STRIPN as i64) as usize;
            o[idx] = scl(col, 1.0 - d as f64 / 7.0);
        }
    }
    o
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
        let same = self
            .slots
            .as_ref()
            .is_some_and(|s| s.0 == self.view.circuits && s.1 == self.view.ups);
        if !same {
            let lay = layout(&self.view);
            self.slots = Some((self.view.circuits.clone(), self.view.ups.clone(), lay));
        }
        if let Some((_, _, sl)) = &self.slots {
            render_with(cv, c.t, &self.view, sl);
        }
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(self.t, &self.view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view_with(labels: &[&str], ws: &[f64]) -> EnergyView {
        let mut v = EnergyView::from_ref("normal");
        v.circuits = labels
            .iter()
            .zip(ws)
            .enumerate()
            .map(|(ci, (l, &w))| EnergyCircuit {
                labels: label_options(l),
                w,
                ci,
            })
            .collect();
        v.total_w = ws.iter().sum();
        v
    }

    fn edges_of(v: &EnergyView) -> Vec<(f64, f64)> {
        let nrg: f64 = v.circuits.iter().map(|c| c.w).sum();
        let (mut acc, mut e) = (0.0, vec![]);
        for c in &v.circuits {
            let w0 = m::round(124.0 * acc / nrg);
            acc += c.w;
            e.push((2.0 + w0, 2.0 + m::round(124.0 * acc / nrg)));
        }
        e
    }

    #[test]
    fn labels_never_truncated_or_on_seam() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let sets: [&[&str]; 4] = [
            &["SRV1", "SRV2", "DSK1", "DSK2", "APC"],
            &["TV", "APPL", "SRV2", "DSK1", "SRV1"],
            &["WWWWW"; 5],
            &["SRV2", "WWWWW", "APPL", "TV", "DSK2"],
        ];
        let weights: [[f64; 5]; 6] = [
            [200.0; 5],
            [542.0, 303.0, 220.0, 273.0, 109.0],
            [1.0, 900.0, 1.0, 900.0, 1.0],
            [900.0, 50.0, 900.0, 50.0, 900.0],
            [100.0, 100.0, 400.0, 100.0, 100.0],
            [300.0, 300.0, 5.0, 300.0, 300.0],
        ];
        for set in sets {
            for ws in weights {
                for n in 1..=5 {
                    let v = view_with(&set[..n], &ws[..n]);
                    let slots = place_labels(&v.circuits, &edges_of(&v));
                    let edges = edges_of(&v);
                    // Five wide labels cannot physically fit side by side in 124 px.
                    let need: f64 = set[..n]
                        .iter()
                        .map(|l| measure(FontId::Mote, &l.to_uppercase(), 1) as f64 + 2.0)
                        .sum();
                    let crowded = need > 120.0;
                    for (i, s) in slots.iter().enumerate() {
                        // Omitted (never shortened) only when no whole-label slot exists.
                        let sliver = crowded || edges[i].1 - edges[i].0 < 12.0;
                        let Some((o, x)) = s else {
                            assert!(sliver, "{set:?} {ws:?} {i}");
                            continue;
                        };
                        let full = set[i].to_uppercase();
                        assert!(
                            *o == full || o.starts_with(&format!("{full} ")),
                            "{set:?} {ws:?} n={n}: {o}"
                        );
                        let lw = measure(FontId::Mote, o, 1) as f64;
                        assert!(*x + lw <= 64.0 || *x >= 64.0, "{set:?} {ws:?}: {o} at {x}");
                    }
                    seamlog_start();
                    let mut cv = Canvas::new();
                    render(&mut cv, 1.0, &v);
                    assert!(seamlog_take().is_empty(), "{set:?} {ws:?} n={n}");
                }
            }
        }
    }

    fn rt_view(labels: &[&str], ws: &[f64]) -> EnergyView {
        let mut v = view_with(labels, ws);
        v.legend = true;
        v
    }

    #[test]
    fn legend_whole_labels_ordered_gapped_no_seam() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let sets: [&[&str]; 5] = [
            &["SRV1", "SRV2", "DSK1", "DSK2", "APC", "TV", "APPL"],
            &["WWWWW"; 7],
            &["WWWWW"; 5],
            &["SRV2", "WWWWW", "APPL", "TV", "DSK2", "APC"],
            &["A", "BB", "CCC", "DDDD", "EEEEE", "FF", "G"],
        ];
        let ws = [220.0, 180.0, 150.0, 90.0, 60.0, 40.0, 300.0];
        for set in sets {
            for n in 5..=set.len() {
                let v = rt_view(&set[..n], &ws[..n]);
                let lg = legend_layout(&v.circuits);
                assert!(lg.len() >= 5.min(n), "{set:?} n={n}: {}", lg.len());
                let mut spans: Vec<(usize, f64, f64)> = vec![];
                let mut last_w = f64::MAX;
                for it in &lg {
                    let l = &v.circuits[it.idx].labels[0];
                    assert_eq!(*l, set[it.idx].to_uppercase());
                    let e1 = it.x + SW_W + SW_GAP + measure(FontId::Mote, l, 1) as f64;
                    assert!(e1 <= 63.0 || it.x >= 64.0, "{l} straddles");
                    assert!(e1 <= 128.0 && it.x >= 0.0);
                    spans.push((it.row, it.x, e1));
                    let w = v.circuits[it.idx].w;
                    assert!(w <= last_w, "not by watts desc");
                    last_w = w;
                }
                for (a, x) in spans.iter().enumerate() {
                    for y in &spans[a + 1..] {
                        if x.0 == y.0 {
                            assert!(y.1 >= x.2 + ENT_GAP || x.1 >= y.2 + ENT_GAP, "gap");
                        }
                    }
                }
                // Dropped entries are the lowest-watt ones.
                let shown: Vec<usize> = lg.iter().map(|i| i.idx).collect();
                let min_shown = shown
                    .iter()
                    .map(|&i| v.circuits[i].w)
                    .fold(f64::MAX, f64::min);
                for (i, c) in v.circuits.iter().enumerate() {
                    if !shown.contains(&i) {
                        assert!(c.w <= min_shown);
                    }
                }
                seamlog_start();
                let mut cv = Canvas::new();
                render(&mut cv, 1.0, &v);
                assert!(seamlog_take().is_empty(), "{set:?} n={n}");
            }
        }
    }

    #[test]
    fn ups_names_fit_with_gaps_no_seam() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let sets: [&[&str]; 3] = [
            &["USV1", "USV2", "UHOME", "UWS1", "UWS2"],
            &["WWWWW"; 5],
            &["USV1", "WWWWW", "UHOME", "UWS1", "UWS2"],
        ];
        for set in sets {
            for bat in [None, Some(4)] {
                let mut v = rt_view(&["A", "B"], &[1.0, 2.0]);
                v.ups = set
                    .iter()
                    .enumerate()
                    .map(|(i, n)| EnergyUps {
                        name: n.to_string(),
                        load_pct: Some(30.0),
                        charge: Some(0.8),
                        on_battery: bat == Some(i),
                        demo_drain: false,
                    })
                    .collect();
                let (pos, _) = ups_layout(&v.ups);
                if set.contains(&"WWWWW") {
                    // Widest names cannot all fit: lowest priority dropped, none shortened.
                    assert!(pos.len() >= 3, "{set:?}");
                } else {
                    assert_eq!(pos.len(), 5, "{set:?}");
                }
                if let Some(b) = bat {
                    assert!(pos.iter().any(|p| p.0 == b));
                }
                let mut last = -10.0;
                for &(i, bx) in &pos {
                    let w = (measure(FontId::Mote, &v.ups[i].name, 1) as f64).max(14.0);
                    let s0 = bx - ((w - 10.0) / 2.0).floor();
                    assert!(s0 >= last + ENT_GAP - 0.01 && s0 >= 0.0 || last < 0.0);
                    assert!(s0 + w <= 63.0 || s0 >= 64.0, "{set:?} seam");
                    assert!(s0 + w <= 128.0);
                    last = s0 + w;
                }
                v.outage = bat.is_some();
                seamlog_start();
                let mut cv = Canvas::new();
                render(&mut cv, 1.0, &v);
                assert!(seamlog_take().is_empty(), "{set:?}");
            }
        }
    }

    #[test]
    fn ups_names_are_clear_of_the_batteries_and_the_chart() {
        use crate::lw::gfx::canvas::W;
        let labels = ["SRV1", "SRV2", "DSK1", "DSK2", "APC", "TV", "APPL"];
        let mut v = rt_view(&labels, &[220.0, 180.0, 150.0, 90.0, 60.0, 40.0, 300.0]);
        v.chart = vec![2600.0; 48];
        let mut cv = Canvas::new();
        render(&mut cv, 1.0, &v);
        let empty = |y: usize| {
            let row = &cv.fb[y * W * 3..(y + 1) * W * 3];
            row.iter().all(|&b| b == 0)
        };
        // legend | chart | names | batteries
        for y in [40, 49, 55, 56] {
            assert!(empty(y), "row {y}");
        }
        for y in [39, 41, 48, 50, 54, 57] {
            assert!(!empty(y), "row {y}");
        }
    }

    #[test]
    fn legend_seven_real_labels_all_fit() {
        let v = rt_view(
            &["SRV1", "SRV2", "DSK1", "DSK2", "APC", "TV", "APPL"],
            &[220.0, 180.0, 150.0, 90.0, 60.0, 40.0, 300.0],
        );
        assert_eq!(legend_layout(&v.circuits).len(), 7);
    }

    #[test]
    fn ups_nulls_hide_cleanly() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let names = ["USV1", "USV2", "UHOME", "UWS1", "UWS2"];
        for mask in 0..8u8 {
            let mut v = EnergyView::from_ref("normal");
            v.ups = names
                .iter()
                .enumerate()
                .map(|(i, n)| EnergyUps {
                    name: n.to_string(),
                    load_pct: (mask & 1 == 0 || i % 2 == 0).then_some(30.0),
                    charge: (mask & 2 == 0 || i % 2 == 1).then_some(0.8),
                    on_battery: mask & 4 != 0 && i == 0,
                    demo_drain: false,
                })
                .collect();
            v.outage = mask & 4 != 0;
            v.outage_line = String::new();
            seamlog_start();
            let mut cv = Canvas::new();
            render(&mut cv, 1.0, &v);
            assert!(seamlog_take().is_empty(), "mask {mask}");
        }
    }

    #[test]
    fn strip_flash_rate_is_capped() {
        for w in [0.0, 1600.0, 5000.0, 1e4, 1e5, 1e6] {
            let mut v = EnergyView::from_ref("normal");
            v.total_w = w;
            v.outage = false;
            for led in [0, 17, 45] {
                let (mut on, mut edges) = (false, 0);
                for f in 0..300 {
                    let lit = strip(f as f64 / 30.0, &v)[led] != [0, 0, 0];
                    edges += usize::from(lit && !on);
                    on = lit;
                }
                // 10 s at <= 3 Hz (+1 for the initial edge).
                assert!(edges <= 31, "{w} W led {led}: {edges}");
            }
        }
    }

    #[test]
    fn rt_palette_separated_and_identity_stable() {
        use crate::lw::gfx::color::to_lab;
        let lab: Vec<[f64; 3]> = RT_COL.iter().map(|&c| to_lab(c)).collect();
        let mut hues: Vec<f64> = lab
            .iter()
            .map(|l| l[2].atan2(l[1]).to_degrees().rem_euclid(360.0))
            .collect();
        for i in 0..7 {
            for j in i + 1..7 {
                let d = ((lab[i][0] - lab[j][0]).powi(2)
                    + (lab[i][1] - lab[j][1]).powi(2)
                    + (lab[i][2] - lab[j][2]).powi(2))
                .sqrt();
                assert!(d >= 0.12, "dE {i}-{j} = {d}");
            }
        }
        hues.sort_by(|a, b| a.total_cmp(b));
        for k in 0..7 {
            let nx = if k == 6 { hues[0] + 360.0 } else { hues[k + 1] };
            assert!(nx - hues[k] >= 45.0, "hue gap {k}: {}", nx - hues[k]);
        }
        for c in RT_COL {
            for bg in [p::TEXT, p::TEXT2, p::VOID, BUS, BUS_OUT] {
                let (a, b) = (to_lab(c), to_lab(bg));
                let d =
                    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                assert!(d >= 0.1, "{c:?} vs {bg:?}: {d}");
            }
        }
        let a = rt_view(&["SRV1", "SRV2", "DSK1"], &[500.0, 300.0, 100.0]);
        let mut b = a.clone();
        b.circuits[0].w = 10.0;
        b.circuits[2].w = 900.0;
        for (i, &c) in RT_COL.iter().enumerate().take(3) {
            assert_eq!(circ_col(&a, i), circ_col(&b, i));
            assert_eq!(circ_col(&a, i), c);
        }
    }
}
