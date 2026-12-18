//! S13 ride (REF `scenes.ride`, `scenes.ridesum`): the live HUD and the 20 s summary after a ride.
//! The HUD shows a 64 sample power history in the sky band (2 px each, coloured by zone), elapsed
//! time, watts, zone, cadence and speed. Zones are fractions of FTP: under 55, 75, 90 and 105 %,
//! then 105 % and over. The summary shows duration, distance, kcal, average and maximum power,
//! average as % of FTP, the estimated FTP (only for rides of 20 minutes or more) and a zone bar.
//! All text sits left of x 63 or right of x 66. Parity: `ride-*`, `ridesum-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::gfx::canvas::{strip_color, Canvas};
use crate::lw::gfx::color::{grad, hex, mix, p, scl, Rgb};
use crate::lw::gfx::font::{text, Align, FontId, TextOpts};
use crate::lw::m;
use std::f64::consts::{PI, TAU};

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 8;
/// Kilometres per mile.
const KM_MI: f64 = 1.609_344;
/// Zone colours, Z1 to Z5.
const ZCOL: [Rgb; 5] = [p::TEXT2, p::ACCENT, p::OK, p::WARN, p::DANGER];

/// Zone 1..=5 of `w` watts at `ftp` watts.
pub fn zone_of(w: f64, ftp: f64) -> usize {
    let q = w * 100.0;
    if q < 55.0 * ftp {
        1
    } else if q < 75.0 * ftp {
        2
    } else if q < 90.0 * ftp {
        3
    } else if q < 105.0 * ftp {
        4
    } else {
        5
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RideView {
    pub watts: Option<f64>,
    pub cadence_rpm: Option<f64>,
    pub speed_kph: Option<f64>,
    pub elapsed_s: Option<f64>,
    /// Power history, oldest first (at most the last 64 are drawn, right aligned).
    pub hist: Vec<f64>,
    pub ftp_w: u32,
    /// Speed in MPH.
    pub imperial: bool,
}

fn watts_at(s: f64) -> f64 {
    m::round(
        (212.0 + 36.0 * m::sin(s * 0.21) + 14.0 * m::sin(s * 0.9 + 1.0) + 30.0 * m::sin(s * 0.047))
            / 5.0,
    ) * 5.0
}

impl RideView {
    /// The REF demo ride at second `sec`.
    pub fn demo(sec: f64) -> Self {
        RideView {
            watts: Some(watts_at(sec)),
            cadence_rpm: Some(88.0 + m::round(3.0 * m::sin(sec * 0.7))),
            speed_kph: Some(32.4),
            elapsed_s: Some(2537.0 + sec),
            hist: (0..64)
                .map(|i| watts_at(sec - 63.0 + f64::from(i)))
                .collect(),
            ftp_w: 230,
            imperial: false,
        }
    }

    /// No data: every value shows a dash.
    pub fn empty(ftp_w: u32, imperial: bool) -> Self {
        RideView {
            watts: None,
            cadence_rpm: None,
            speed_kph: None,
            elapsed_s: None,
            hist: Vec::new(),
            ftp_w,
            imperial,
        }
    }

    /// REF scenario `state` (`watts`, `rpm`, `speed`, `elapsed`, `ftp`, `hist`, `unit`); `None`
    /// without `watts` (the REF then runs its demo).
    pub fn from_state(v: &serde_json::Value) -> Option<Self> {
        v.get("watts")?;
        Some(RideView {
            watts: v["watts"].as_f64(),
            cadence_rpm: v["rpm"].as_f64(),
            speed_kph: v["speed"].as_f64(),
            elapsed_s: v["elapsed"].as_f64(),
            hist: v["hist"]
                .as_array()
                .map(|a| a.iter().filter_map(serde_json::Value::as_f64).collect())
                .unwrap_or_default(),
            ftp_w: v["ftp"].as_u64().filter(|f| *f > 0).unwrap_or(200) as u32,
            imperial: v["unit"].as_str() == Some("f"),
        })
    }

    fn zone(&self) -> Option<usize> {
        self.watts.map(|w| zone_of(w, f64::from(self.ftp_w)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RideSumView {
    pub elapsed_s: Option<f64>,
    pub distance_km: Option<f64>,
    pub kcal: Option<f64>,
    pub avg_w: Option<f64>,
    pub max_w: Option<f64>,
    pub ftp_w: u32,
    /// Seconds in each zone, Z1 to Z5.
    pub zones: [u32; 5],
    pub est_ftp_w: Option<u32>,
    /// Distance in miles.
    pub imperial: bool,
}

impl RideSumView {
    /// REF scenario `state` (`elapsed`, `dist`, `kcal`, `avg`, `max`, `ftp`, `zones`, `est`, `unit`).
    pub fn from_state(v: &serde_json::Value) -> Self {
        let mut zones = [0u32; 5];
        if let Some(a) = v["zones"].as_array() {
            for (z, x) in zones.iter_mut().zip(a) {
                *z = x.as_u64().unwrap_or(0) as u32;
            }
        }
        RideSumView {
            elapsed_s: v["elapsed"].as_f64(),
            distance_km: v["dist"].as_f64(),
            kcal: v["kcal"].as_f64(),
            avg_w: v["avg"].as_f64(),
            max_w: v["max"].as_f64(),
            ftp_w: v["ftp"].as_u64().filter(|f| *f > 0).unwrap_or(200) as u32,
            zones,
            est_ftp_w: v["est"].as_f64().map(|e| m::round(e) as u32),
            imperial: v["unit"].as_str() == Some("f"),
        }
    }

    /// The REF demo summary.
    pub fn demo() -> Self {
        RideSumView {
            elapsed_s: Some(2537.0),
            distance_km: Some(21.3),
            kcal: Some(612.0),
            avg_w: Some(187.0),
            max_w: Some(412.0),
            ftp_w: 200,
            zones: [180, 640, 900, 640, 177],
            est_ftp_w: Some(210),
            imperial: false,
        }
    }

    /// Index (0..5) of the zone with the most seconds (the first on a tie); `None` without any.
    pub fn dominant(&self) -> Option<usize> {
        let mut dom = 0;
        for i in 0..5 {
            if self.zones[i] > self.zones[dom] {
                dom = i;
            }
        }
        (self.zones.iter().sum::<u32>() > 0).then_some(dom)
    }
}

/// `H:MM:SS`, capped at 99:59:59.
pub fn hms(sec: f64) -> String {
    let n = m::floor(sec).clamp(0.0, 359_999.0) as i64;
    format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
}

/// `H:MM`, capped at 99:59.
pub fn hm_short(sec: f64) -> String {
    let mn = m::floor(sec / 60.0).clamp(0.0, 5999.0) as i64;
    format!("{}:{:02}", mn / 60, mn % 60)
}

/// One decimal, capped at 999.9.
pub fn tenth(x: f64) -> String {
    let r = m::round(x * 10.0).clamp(0.0, 9999.0) as i64;
    format!("{}.{}", r / 10, r % 10)
}

fn outline() -> TextOpts {
    TextOpts {
        outline: Some(hex("#000000")),
        ..TextOpts::default()
    }
}

fn right(o: TextOpts) -> TextOpts {
    TextOpts {
        align: Align::Right,
        ..o
    }
}

pub fn render(cv: &mut Canvas, t: f64, v: &RideView) {
    let ftp = f64::from(v.ftp_w);
    let z = v.zone();
    let zc = z.map_or(p::TEXT2, |z| ZCOL[z - 1]);
    cv.vgrad(
        0.0,
        0.0,
        128,
        22,
        &[
            (0.0, hex("#1c2a78")),
            (0.55, hex("#3a2a7a")),
            (1.0, hex("#e0457b")),
        ],
        6,
        1.0,
    );
    let sun = [(0.0, hex("#ffd23f")), (1.0, hex("#ff4f8a"))];
    for y in 0..14 {
        let d = f64::from(14 - y);
        let wd = m::round(m::sqrt(f64::max(0.0, 14.0 * 14.0 - d * d)));
        let cut = y > 5 && (i64::from(y) + m::floor(t * 2.0) as i64) % 3 == 0;
        if !cut {
            cv.hl(
                64.0 - wd,
                f64::from(22 - 14 + y),
                (wd * 2.0) as i32,
                grad(&sun, f64::from(y) / 14.0, Some(5)),
                1.0,
            );
        }
    }
    cv.rect(0.0, 22.0, 128, 42, hex("#1c1040"), 1.0);
    let rate = v.speed_kph.unwrap_or(0.0) / 40.0;
    let pc = (t * rate) % 1.0;
    for i in -9..=9 {
        cv.line(
            64.0,
            22.0,
            64.0 + f64::from(i) * 17.0,
            63.0,
            hex("#a02a8a"),
            0.9,
        );
    }
    for k in 0..9 {
        let u = (f64::from(k) + pc) / 9.0;
        let yy = 22.0 + 42.0 * m::pow(u, 2.3);
        cv.hl(0.0, m::round(yy), 128, hex("#e0457b"), 0.3 + 0.7 * u);
    }
    cv.hl(0.0, 22.0, 128, hex("#ff7ab0"), 1.0);
    let hist = &v.hist[v.hist.len().saturating_sub(64)..];
    for (i, ww) in hist.iter().enumerate() {
        let hh = 2 + m::round(f64::min(*ww, 2.0 * ftp) / (2.0 * ftp) * 17.0) as i32;
        let zz = ZCOL[zone_of(*ww, ftp) - 1];
        let xx = f64::from((64 - hist.len() + i) as i32 * 2);
        cv.rect(xx, f64::from(22 - hh), 2, hh, scl(zz, 0.8), 1.0);
        cv.hl(xx, f64::from(22 - hh), 2, mix(zz, hex("#ffffff"), 0.3), 1.0);
    }
    let o = outline();
    let el = v.elapsed_s.map_or_else(|| "-:--:--".into(), hms);
    text(cv, FontId::Glyph, &el, 4.0, 2.0, p::TEXT, &o);
    let w_txt = v
        .watts
        .map_or_else(|| "--".into(), |w| format!("{}", m::round(w) as i64));
    let wd2 = text(cv, FontId::Slab, &w_txt, 4.0, 30.0, zc, &o) as f64;
    text(
        cv,
        FontId::Slab,
        "W",
        4.0 + wd2 + 2.0,
        30.0,
        mix(zc, hex("#000000"), 0.25),
        &o,
    );
    let rpm_txt = v
        .cadence_rpm
        .map_or_else(|| "--".into(), |r| format!("{}", m::round(r) as i64));
    text(cv, FontId::Slab, &rpm_txt, 124.0, 30.0, p::TEXT, &right(o));
    let zl = z.map_or_else(|| "ZONE --".into(), |z| format!("Z{z} ZONE"));
    text(cv, FontId::Mote, &zl, 4.0, 47.0, zc, &o);
    text(cv, FontId::Mote, "RPM", 124.0, 47.0, p::TEXT, &right(o));
    let rv = match v.cadence_rpm {
        Some(r) if r != 0.0 => (t * r / 60.0) % 1.0,
        _ => 0.0,
    };
    let (rcx, rcy) = (113.0, 18.0);
    cv.ring(rcx, rcy, 6.0, p::STRUCTURE, 1.0, 1.0);
    cv.arc(
        rcx,
        rcy,
        6.0,
        -PI / 2.0 + rv * TAU - 0.9,
        -PI / 2.0 + rv * TAU,
        p::TEXT2,
        1.0,
        2.0,
    );
    if rv < 0.2 {
        cv.disc(rcx, rcy, 2.0, p::TEXT, 1.0 - rv * 5.0);
    }
    let sp = v.speed_kph.map_or_else(
        || "--.-".into(),
        |s| tenth(if v.imperial { s / KM_MI } else { s }),
    );
    let unit = if v.imperial { " MPH" } else { " KM/H" };
    text(
        cv,
        FontId::Mote,
        &format!("{sp}{unit}"),
        124.0,
        57.0,
        p::TEXT,
        &right(o),
    );
}

pub fn strip(t: f64, v: &RideView) -> Vec<Rgb> {
    let zc = v.zone().map_or(p::TEXT2, |z| ZCOL[z - 1]);
    let rv = match v.cadence_rpm {
        Some(r) if r != 0.0 => (t * r / 60.0) % 1.0,
        _ => 1.0,
    };
    strip_color(zc, 0.45 + 0.55 * (1.0 - rv))
}

pub fn render_sum(cv: &mut Canvas, v: &RideSumView) {
    let ftp = f64::from(v.ftp_w);
    let o = TextOpts::default();
    text(cv, FontId::Mote, "RIDE", 4.0, 4.0, p::TEXT2, &o);
    let el = v.elapsed_s.map_or_else(|| "-:--".into(), hm_short);
    text(cv, FontId::Slab, &el, 4.0, 12.0, p::TEXT, &outline());
    let dist = v.distance_km.map_or_else(
        || "--".into(),
        |d| tenth(if v.imperial { d / KM_MI } else { d }),
    );
    let dw = text(cv, FontId::Glyph, &dist, 4.0, 33.0, p::TEXT, &o) as f64;
    text(
        cv,
        FontId::Mote,
        if v.imperial { "MI" } else { "KM" },
        4.0 + dw + 3.0,
        34.0,
        p::TEXT2,
        &o,
    );
    let kc = v
        .kcal
        .map_or_else(|| "--".into(), |k| format!("{}", m::round(k) as i64));
    let kw = text(cv, FontId::Glyph, &kc, 4.0, 45.0, p::TEXT, &o) as f64;
    text(cv, FontId::Mote, "KCAL", 4.0 + kw + 3.0, 46.0, p::TEXT2, &o);
    let num = |x: Option<f64>| x.map_or_else(|| "--".into(), |x| format!("{}", m::round(x) as i64));
    let mut rows: Vec<(&str, String)> = vec![
        ("AVG W", num(v.avg_w)),
        ("MAX W", num(v.max_w)),
        (
            "%FTP",
            v.avg_w.map_or_else(
                || "--".into(),
                |a| format!("{}%", m::round(a / ftp * 100.0) as i64),
            ),
        ),
    ];
    if let Some(e) = v.est_ftp_w {
        rows.push(("EST FTP", format!("{e}")));
    }
    for (i, (lab, val)) in rows.iter().enumerate() {
        let y = f64::from(i as i32 * 11);
        text(cv, FontId::Mote, lab, 66.0, 5.0 + y, p::TEXT2, &o);
        let c = if i == 3 { p::OK } else { p::TEXT };
        text(cv, FontId::Glyph, val, 124.0, 4.0 + y, c, &right(o));
    }
    cv.rect(66.0, 50.0, 60, 8, p::STRUCTURE, 1.0);
    let tot: f64 = v.zones.iter().map(|z| f64::from(*z)).sum();
    let (mut acc, mut x0) = (0.0, 66.0);
    for (i, z) in v.zones.iter().enumerate() {
        acc += f64::from(*z);
        let x1 = if tot > 0.0 {
            66.0 + m::round(60.0 * acc / tot)
        } else {
            66.0
        };
        if x1 > x0 {
            cv.rect(x0, 50.0, (x1 - x0) as i32, 8, ZCOL[i], 1.0);
        }
        x0 = x1;
    }
}

pub fn strip_sum(v: &RideSumView) -> Vec<Rgb> {
    strip_color(v.dominant().map_or(p::TEXT2, |d| ZCOL[d]), 0.5)
}

pub struct RideScene {
    pub view: RideView,
    t: f64,
}

impl RideScene {
    pub fn new(view: RideView) -> Self {
        RideScene { view, t: 0.0 }
    }
}

impl Scene for RideScene {
    fn id(&self) -> &'static str {
        "ride"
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

pub struct RideSumScene {
    pub view: RideSumView,
}

impl RideSumScene {
    pub fn new(view: RideSumView) -> Self {
        RideSumScene { view }
    }
}

impl Scene for RideSumScene {
    fn id(&self) -> &'static str {
        "ridesum"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &mut FrameCtx) {
        render_sum(cv, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip_sum(&self.view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::font::measure;

    #[test]
    fn zones_follow_percent_of_ftp() {
        let z = |w| zone_of(w, 200.0);
        assert_eq!(
            [
                z(0.0),
                z(109.9),
                z(110.0),
                z(149.0),
                z(150.0),
                z(179.0),
                z(180.0),
                z(209.0),
                z(210.0),
                z(900.0)
            ],
            [1, 1, 2, 2, 3, 3, 4, 4, 5, 5]
        );
        assert_eq!(zone_of(200.0, 300.0), 2);
    }

    #[test]
    fn formats_cap_and_convert() {
        assert_eq!(hms(2537.9), "0:42:17");
        assert_eq!(hms(1e9), "99:59:59");
        assert_eq!(hm_short(4260.0), "1:11");
        assert_eq!(tenth(32.44), "32.4");
        assert_eq!(tenth(160.8 / KM_MI), "99.9");
        assert_eq!(tenth(-1.0), "0.0");
    }

    #[test]
    fn worst_case_text_fits_its_half() {
        let s = |f, t: &str| measure(f, t, 1);
        // Watts and the W after it stay in the left half; cadence and speed start right of it.
        assert!(4 + s(FontId::Slab, "1000") + 2 + s(FontId::Slab, "W") <= 62);
        assert!(124 - s(FontId::Slab, "120") >= 66);
        assert!(124 - s(FontId::Mote, "160.8 KM/H") >= 66);
        assert!(4 + s(FontId::Glyph, "99:59:59") <= 62);
        assert!(4 + s(FontId::Slab, "99:59") <= 62);
        assert!(4 + s(FontId::Glyph, "999.9") + 3 + s(FontId::Mote, "KM") <= 62);
        assert!(4 + s(FontId::Glyph, "99999") + 3 + s(FontId::Mote, "KCAL") <= 62);
        assert!(66 + s(FontId::Mote, "EST FTP") + 2 + s(FontId::Glyph, "1000") <= 126);
        assert!(66 + s(FontId::Mote, "AVG W") + 2 + s(FontId::Glyph, "3000") <= 126);
    }

    #[test]
    fn dominant_zone_and_empty() {
        let mut v = RideSumView::demo();
        assert_eq!(v.dominant(), Some(2));
        v.zones = [0; 5];
        assert_eq!(v.dominant(), None);
    }
}
